export type OverlaySize = 'small' | 'medium' | 'large';

// The ON AIR light box, at roughly the 2.6:1 proportions of a studio sign.
export const VISUALIZER_CONFIG: Record<OverlaySize, { className: string }> = {
    small: { className: 'w-[92px] h-[36px]' },
    medium: { className: 'w-[124px] h-[46px]' },
    large: { className: 'w-[168px] h-[62px]' },
};
