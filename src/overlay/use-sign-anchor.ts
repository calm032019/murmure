import { currentMonitor, getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useState } from 'react';

export type SignAnchor = 'top' | 'bottom';

// The sign stays at the centre of the overlay window wherever it is dragged.
// Text panels open towards the middle of the screen: above the sign when it
// sits in the lower half (e.g. parked on the taskbar), below it otherwise.
export const useSignAnchor = (fallback: SignAnchor) => {
    const [anchor, setAnchor] = useState<SignAnchor>(fallback);

    useEffect(() => {
        const win = getCurrentWindow();
        let cancelled = false;
        const update = async () => {
            try {
                const [pos, size, monitor] = await Promise.all([
                    win.outerPosition(),
                    win.outerSize(),
                    currentMonitor(),
                ]);
                if (cancelled || monitor == null) return;
                const center = pos.y + size.height / 2;
                const middle = monitor.position.y + monitor.size.height / 2;
                setAnchor(center > middle ? 'bottom' : 'top');
            } catch {
                setAnchor(fallback);
            }
        };
        update();
        const unlisten = win.onMoved(() => update());
        return () => {
            cancelled = true;
            unlisten.then((u) => u());
        };
    }, [fallback]);

    return anchor;
};
