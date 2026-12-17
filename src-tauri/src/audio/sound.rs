use log::{debug, error, info, warn};
use rodio::Source;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
pub const STREAM_WARMUP_DURATION: Duration = Duration::from_millis(100);

const MAX_SOUND_GAIN: f32 = 11.0;

pub const MIN_SOUND_VOLUME_PERCENT: u8 = 10;
pub const MAX_SOUND_VOLUME_PERCENT: u8 = 100;

fn gain_from_percent(percent: u8) -> f32 {
    let percent = percent.clamp(MIN_SOUND_VOLUME_PERCENT, MAX_SOUND_VOLUME_PERCENT);
    let ratio = f32::from(percent) / 100.0;
    MAX_SOUND_GAIN * ratio * ratio
}

pub enum Sound {
    StartRecording,
    StopRecording,
}

impl Sound {
    fn filename(&self) -> &'static str {
        match self {
            Sound::StartRecording => "start_record.mp3",
            Sound::StopRecording => "stop_record.mp3",
        }
    }
}

enum SoundRequest {
    Play(Sound, f32),
    PlayCue(&'static [u8], f32),
    Prewarm,
}

// Studio cues: spoken clips (24 kHz mono WAV) compiled into the exe so a
// plain exe swap carries them. One plays before the mic opens; "that's a
// wrap" now and then replaces the stop sound.
const CUES: [(&[u8], Duration); 3] = [
    (include_bytes!("../../assets/cues/live.wav"), Duration::from_millis(4410)),
    (include_bytes!("../../assets/cues/rolling.wav"), Duration::from_millis(2350)),
    (include_bytes!("../../assets/cues/silence.wav"), Duration::from_millis(3680)),
];
const WRAP: &[u8] = include_bytes!("../../assets/cues/wrap.wav");
// Roughly one stop in five.
const WRAP_ONE_IN: u32 = 5;

static LAST_CUE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

fn pseudo_random() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() ^ (d.as_secs() as u32).wrapping_mul(2654435761))
        .unwrap_or(0)
}

// The clips peak near full scale, so they never get the beeps' boost.
fn cue_gain(percent: u8) -> f32 {
    let percent = percent.clamp(MIN_SOUND_VOLUME_PERCENT, MAX_SOUND_VOLUME_PERCENT);
    (f32::from(percent) / 100.0).sqrt()
}

/// With studio cues on, plays a random cue (never the same one twice in a
/// row) and blocks until it has finished, so the mic never hears it.
/// Returns whether a cue played, in which case the start beep is skipped.
pub fn play_start_cue_blocking(app: &AppHandle) -> bool {
    let settings = crate::settings::load_settings(app);
    if !settings.sound_enabled || !settings.studio_cues {
        return false;
    }
    let Some(manager) = app.try_state::<SoundManager>() else {
        return false;
    };
    let last = LAST_CUE.load(std::sync::atomic::Ordering::Relaxed);
    let mut index = pseudo_random() as usize % CUES.len();
    if index == last {
        index = (index + 1) % CUES.len();
    }
    LAST_CUE.store(index, std::sync::atomic::Ordering::Relaxed);
    let (bytes, length) = CUES[index];
    if manager
        .tx
        .send(SoundRequest::PlayCue(bytes, cue_gain(settings.sound_volume)))
        .is_err()
    {
        return false;
    }
    // Covers the output warm-up on a cold stream plus a short beat after.
    thread::sleep(length + STREAM_WARMUP_DURATION + Duration::from_millis(150));
    true
}

/// The stop sound, or now and then "that's a wrap" when studio cues are on.
pub fn play_stop_sound(app: &AppHandle) {
    let settings = crate::settings::load_settings(app);
    if settings.sound_enabled && settings.studio_cues && pseudo_random() % WRAP_ONE_IN == 0 {
        if let Some(manager) = app.try_state::<SoundManager>() {
            let _ = manager
                .tx
                .send(SoundRequest::PlayCue(WRAP, cue_gain(settings.sound_volume)));
            return;
        }
    }
    play_sound(app, Sound::StopRecording);
}

pub struct SoundManager {
    tx: Sender<SoundRequest>,
}

fn resolve_sound_path(app: &AppHandle, filename: &str) -> Option<PathBuf> {
    crate::utils::resources::resolve_resource_path(app, &format!("audio/{}", filename))
}

fn load_sound_bytes(app: &AppHandle, filename: &str) -> Option<Vec<u8>> {
    if let Some(path) = resolve_sound_path(app, filename) {
        if let Ok(mut file) = File::open(&path) {
            let mut buffer = Vec::new();
            if file.read_to_end(&mut buffer).is_ok() {
                debug!("Loaded sound: {:?}", path);
                return Some(buffer);
            }
        }
    }
    warn!("Failed to load sound: {}", filename);
    None
}

fn open_output_stream() -> Option<rodio::MixerDeviceSink> {
    match rodio::DeviceSinkBuilder::from_default_device() {
        Ok(builder) => match builder.open_sink_or_fallback() {
            Ok(stream) => {
                info!("Audio output stream opened");
                Some(stream)
            }
            Err(e) => {
                error!("Failed to open audio output stream: {}", e);
                None
            }
        },
        Err(e) => {
            error!("Failed to get default audio device: {}", e);
            None
        }
    }
}

pub fn init_sound_system(app: &AppHandle) {
    let (tx, rx) = std::sync::mpsc::channel::<SoundRequest>();
    let app_handle = app.clone();

    thread::spawn(move || {
        // Preload sounds
        let mut sound_cache = HashMap::new();
        sound_cache.insert(
            Sound::StartRecording.filename(),
            load_sound_bytes(&app_handle, Sound::StartRecording.filename()),
        );
        sound_cache.insert(
            Sound::StopRecording.filename(),
            load_sound_bytes(&app_handle, Sound::StopRecording.filename()),
        );

        let mut stream_handle: Option<rodio::MixerDeviceSink> = None;

        loop {
            let received = if stream_handle.is_some() {
                rx.recv_timeout(STREAM_IDLE_TIMEOUT)
            } else {
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };

            match received {
                Ok(request) => {
                    let just_opened = stream_handle.is_none();
                    if just_opened {
                        stream_handle = open_output_stream();
                    }
                    let Some(ref sh) = stream_handle else {
                        continue;
                    };

                    if just_opened || matches!(request, SoundRequest::Prewarm) {
                        // The device drops samples while waking up from a cold
                        // open or from an idle suspend (ALSA dmix, PipeWire,
                        // CoreAudio). Play a quiet tone and wait for it before
                        // the actual sound.
                        let warmup = rodio::Player::connect_new(sh.mixer());
                        warmup.append(
                            rodio::source::SineWave::new(440.0)
                                .take_duration(STREAM_WARMUP_DURATION)
                                .amplify(0.001),
                        );
                        warmup.detach();
                        thread::sleep(STREAM_WARMUP_DURATION);
                    }

                    if let SoundRequest::PlayCue(bytes, gain) = request {
                        match rodio::Decoder::new(std::io::Cursor::new(bytes)) {
                            Ok(source) => {
                                let sink = rodio::Player::connect_new(sh.mixer());
                                sink.append(source.amplify(gain));
                                sink.detach();
                            }
                            Err(_) => error!("Failed to decode studio cue"),
                        }
                        continue;
                    }
                    let SoundRequest::Play(sound, gain) = request else {
                        continue;
                    };

                    let filename = sound.filename();
                    if let Some(Some(bytes)) = sound_cache.get(filename) {
                        let cursor = std::io::Cursor::new(bytes.clone());
                        if let Ok(source) = rodio::Decoder::new(cursor) {
                            let sink = rodio::Player::connect_new(sh.mixer());
                            sink.append(source.amplify(gain));
                            sink.detach();
                        } else {
                            error!("Failed to decode sound: {}", filename);
                        }
                    } else {
                        warn!("Sound not found in cache: {}", filename);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    // Timeout can only fire while the stream is open.
                    info!("Audio output stream idle; closing to allow sleep");
                    stream_handle = None;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    app.manage(SoundManager { tx });
}

pub fn play_sound(app: &AppHandle, sound: Sound) {
    let settings = crate::settings::load_settings(app);
    if !settings.sound_enabled {
        return;
    }
    let gain = gain_from_percent(settings.sound_volume);
    if let Some(manager) = app.try_state::<SoundManager>() {
        let _ = manager.tx.send(SoundRequest::Play(sound, gain));
    } else {
        warn!("SoundManager not initialized");
    }
}

/// Opens and warms up the output stream ahead of the next sound.
/// No-op when sounds are disabled.
pub fn prewarm(app: &AppHandle) {
    if !crate::settings::load_settings(app).sound_enabled {
        return;
    }
    if let Some(manager) = app.try_state::<SoundManager>() {
        let _ = manager.tx.send(SoundRequest::Prewarm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_cues_decode_and_match_their_lengths() {
        use rodio::Source;
        for (bytes, length) in CUES {
            let source = rodio::Decoder::new(std::io::Cursor::new(bytes)).expect("cue decodes");
            let measured = source.total_duration().expect("wav has a length");
            let diff = measured.as_millis() as i64 - length.as_millis() as i64;
            assert!(diff.abs() < 20, "cue length off by {} ms", diff);
        }
        assert!(rodio::Decoder::new(std::io::Cursor::new(WRAP)).is_ok());
    }

    #[test]
    fn cue_gain_never_boosts() {
        assert!(cue_gain(100) <= 1.0);
        assert!(cue_gain(10) > 0.0);
    }

    #[test]
    fn default_percent_gives_the_requested_boost() {
        assert!((gain_from_percent(50) - 2.75).abs() < 0.01);
    }

    #[test]
    fn thirty_percent_keeps_the_current_volume() {
        assert!((gain_from_percent(30) - 0.99).abs() < 0.01);
    }

    #[test]
    fn full_scale_stays_within_the_measured_headroom() {
        assert!((gain_from_percent(100) - 11.0).abs() < 0.01);
    }

    #[test]
    fn clamps_below_the_minimum() {
        assert_eq!(gain_from_percent(0), gain_from_percent(10));
    }

    #[test]
    fn clamps_above_the_maximum() {
        assert_eq!(gain_from_percent(255), gain_from_percent(100));
    }

    #[test]
    fn curve_is_monotonic() {
        for percent in 10..100u8 {
            assert!(gain_from_percent(percent) < gain_from_percent(percent + 1));
        }
    }
}
