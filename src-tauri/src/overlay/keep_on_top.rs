// The taskbar is a topmost window too, and clicking it lifts it above every
// other topmost window, so a sign parked on the taskbar would vanish behind it
// at the first click. While the overlay is visible this re-asserts its place
// at the top of the z-order twice a second, without activating it.
#[cfg(target_os = "windows")]
pub fn start(window: tauri::WebviewWindow) {
    use std::thread;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsWindow, IsWindowVisible, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOOWNERZORDER, SWP_NOSENDCHANGING, SWP_NOSIZE,
    };

    let Ok(handle) = window.hwnd() else {
        return;
    };
    let hwnd = handle.0 as isize;
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        let hwnd = hwnd as HWND;
        if unsafe { IsWindow(hwnd) } == 0 {
            break;
        }
        if unsafe { IsWindowVisible(hwnd) } == 0 {
            continue;
        }
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING,
            );
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn start(_window: tauri::WebviewWindow) {}
