import { useEffect, useRef, useState } from 'react';
import { cn } from '@/components/lib/utils';
import { useLevelState } from '@/features/home/audio-visualizer/hooks/use-level-state';
import './on-air-sign.css';

interface OnAirSignProps {
    lit: boolean;
    // A faint pulse while the transcript or AI cleanup is still being made.
    isProcessing?: boolean;
    // Overrides the live mic level (for static previews).
    level?: number;
    className?: string;
}

// A backlit studio "ON AIR" light box. Dark when idle; switches on (with a
// short tube-strike flicker) while the mic is live, and its glow swells a
// little with your voice.
export const OnAirSign = ({ lit, isProcessing = false, level: levelProp, className }: OnAirSignProps) => {
    const { level: micLevel } = useLevelState();
    const level = levelProp ?? micLevel;
    const [striking, setStriking] = useState(false);
    const wasLit = useRef(lit);

    useEffect(() => {
        if (lit && !wasLit.current) {
            setStriking(true);
            const t = setTimeout(() => setStriking(false), 380);
            wasLit.current = lit;
            return () => clearTimeout(t);
        }
        wasLit.current = lit;
    }, [lit]);

    const glow = lit ? Math.min(1, 0.55 + level * 1.6) : 0;

    return (
        <div
            role="status"
            aria-label={lit ? 'On air: recording' : 'Off air'}
            className={cn(
                'on-air',
                lit && 'on-air--lit',
                striking && 'on-air--strike',
                !lit && isProcessing && 'on-air--processing',
                className
            )}
            style={{ '--on-air-glow': glow } as React.CSSProperties}
        >
            <div className="on-air__panel">
                <span className="on-air__text">ON AIR</span>
            </div>
        </div>
    );
};
