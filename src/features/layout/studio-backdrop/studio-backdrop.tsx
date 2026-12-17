// The sound stage behind the app: black drapes hanging in soft folds, an
// overhead tungsten work light pooling in the middle, and a dark floor.
export const StudioBackdrop = () => (
    <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-0 overflow-hidden"
        style={{
            background: [
                // Work light cone from above.
                'radial-gradient(ellipse 45% 60% at 55% -8%, rgb(255 214 150 / 0.11), rgb(255 214 150 / 0.03) 55%, transparent 75%)',
                // Light pooling on the floor.
                'radial-gradient(ellipse 40% 14% at 55% 102%, rgb(255 214 150 / 0.06), transparent 70%)',
                // Drape folds.
                'repeating-linear-gradient(90deg, rgb(0 0 0 / 0) 0px, rgb(0 0 0 / 0.22) 38px, rgb(255 236 205 / 0.018) 64px, rgb(0 0 0 / 0) 92px)',
                // Edge falloff.
                'radial-gradient(ellipse 90% 90% at 55% 40%, transparent 55%, rgb(0 0 0 / 0.55))',
                '#0e0d0c',
            ].join(', '),
        }}
    />
);
