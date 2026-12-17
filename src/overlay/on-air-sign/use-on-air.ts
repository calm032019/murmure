import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';

// True while the microphone is capturing. The backend flips it off the moment
// recording stops, before transcription, so the sign goes dark on release.
export const useOnAir = () => {
    const [onAir, setOnAir] = useState(false);

    useEffect(() => {
        invoke<boolean>('get_on_air')
            .then((v) => setOnAir(Boolean(v)))
            .catch(() => {});
        const unlisten = listen<boolean>('on-air', (e) => setOnAir(Boolean(e.payload)));
        return () => {
            unlisten.then((u) => u());
        };
    }, []);

    return onAir;
};
