import { useLLMState } from '@/features/home/audio-visualizer/hooks/use-llm-state';
import { useStreamingState } from './streaming-text/use-streaming-state';
import { StreamingText } from './streaming-text/streaming-text';
import clsx from 'clsx';
import { SIGN_HEIGHT, VISUALIZER_CONFIG } from './visualizer-config';
import { useOverlayConfig } from './use-overlay-config';
import { useOverlayError } from './use-overlay-error';
import { useModeFlash } from './mode-flash/hooks/use-mode-flash';
import { useLlmPromptFlash } from './mode-flash/hooks/use-llm-prompt-flash';
import { ModeFlash } from './mode-flash/mode-flash';
import { CancelButton } from './cancel-button';
import { useOverlayInputRegion } from './use-overlay-input-region';
import { useOverlayDrag } from './use-overlay-drag';
import { useTransformProcessing } from './use-transform-processing';
import { ResultPanel } from './result-panel/result-panel';
import { OnAirSign } from './on-air-sign/on-air-sign';
import { useOnAir } from './on-air-sign/use-on-air';
import { useSignAnchor } from './use-sign-anchor';
import { useResultPanel } from './result-panel/hooks/use-result-panel';

export const Overlay = () => {
    const { overlaySize, overlayPosition, streamingTextSettings, resultPanelDurationSecs } = useOverlayConfig();
    const onAir = useOnAir();
    const anchor = useSignAnchor(overlayPosition === 'top' ? 'top' : 'bottom');
    const resultPanel = useResultPanel(resultPanelDurationSecs, overlayPosition !== undefined);
    const error = useOverlayError();
    const { frozenSegments, provisional, hasStreamingText } = useStreamingState();
    const { text: flashText, isFadingOut } = useModeFlash();
    const { promptName } = useLlmPromptFlash();
    const { isProcessing } = useLLMState();
    const { isTransformProcessing } = useTransformProcessing();
    const setRoot = useOverlayInputRegion();
    const dragHandlers = useOverlayDrag();
    const showPromptName = promptName != null && !hasStreamingText;

    const renderContent = () => {
        if (error != null) {
            return (
                <span
                    data-interactive
                    className={clsx(
                        'text-[8px]',
                        'font-medium',
                        'truncate',
                        'flex',
                        'items-center',
                        'justify-center',
                        'h-9',
                        'px-3',
                        'rounded-full',
                        'studio-pill',
                        'animate-in',
                        'fade-in',
                        'zoom-in',
                        'duration-200',
                        'text-red-500'
                    )}
                >
                    {error}
                </span>
            );
        }
        if (flashText != null && !hasStreamingText) {
            return <ModeFlash text={flashText} isFadingOut={isFadingOut} />;
        }
        if (resultPanel.result != null) {
            return (
                <ResultPanel
                    key={resultPanel.showId}
                    text={resultPanel.result.text}
                    promptName={resultPanel.result.promptName}
                    mode={resultPanel.result.mode}
                    textWidth={streamingTextSettings.textWidth}
                    fontSize={streamingTextSettings.fontSize}
                    maxLines={streamingTextSettings.maxLines}
                    durationSecs={resultPanel.shownDurationSecs}
                    isPaused={resultPanel.isPaused}
                    isCopied={resultPanel.isCopied}
                    onCopy={resultPanel.copy}
                    onPause={resultPanel.pause}
                    onResume={resultPanel.resume}
                    onClose={resultPanel.close}
                />
            );
        }

        const visualizer = (
            <div className="relative w-fit">
                <div
                    data-interactive
                    {...dragHandlers}
                    className={clsx('cursor-grab', VISUALIZER_CONFIG[overlaySize].className)}
                >
                    <OnAirSign lit={onAir} isProcessing={isProcessing || isTransformProcessing} />
                </div>
                {/* Sized to the sign so the button sits on its corner. Hidden while the
                    sign is idle in always-on mode: there is nothing to cancel. */}
                <div className="pointer-events-none absolute inset-0">
                    {(onAir || isProcessing || isTransformProcessing) && <CancelButton size={overlaySize} />}
                </div>
            </div>
        );

        const textBlock = (() => {
            if (showPromptName) {
                return (
                    <div
                        data-interactive
                        className={clsx(
                            'max-w-[160px]',
                            'truncate',
                            'text-center',
                            'rounded-full',
                            'studio-pill',
                            'px-2',
                            'py-1',
                            'text-[10px]',
                            'font-normal',
                            'text-white',
                            'transition-opacity',
                            'duration-200'
                        )}
                    >
                        {promptName}
                    </div>
                );
            }
            if (hasStreamingText) {
                return (
                    <div data-interactive className={clsx('w-fit', 'rounded-2xl', 'studio-pill')}>
                        <StreamingText
                            frozenSegments={frozenSegments}
                            provisional={provisional}
                            textWidth={streamingTextSettings.textWidth}
                            fontSize={streamingTextSettings.fontSize}
                            maxLines={streamingTextSettings.maxLines}
                        />
                    </div>
                );
            }
            return null;
        })();

        const topBlock = textBlock != null && (
            <div className={clsx(anchor === 'bottom' ? 'mb-1' : 'mt-1')}>{textBlock}</div>
        );

        return (
            <div className="flex flex-col items-center w-full">
                {anchor === 'bottom' ? (
                    <>
                        {topBlock}
                        {visualizer}
                    </>
                ) : (
                    <>
                        {visualizer}
                        {topBlock}
                    </>
                )}
            </div>
        );
    };

    if (overlayPosition === undefined) return null;

    // Pin the sign's edge so its centre lands on the window's centre, which
    // is the point that gets dragged around and saved.
    const signHalf = SIGN_HEIGHT[overlaySize] / 2;
    const pin = `calc(50vh - ${signHalf}px)`;

    return (
        <div
            ref={setRoot}
            style={anchor === 'bottom' ? { paddingBottom: pin } : { paddingTop: pin }}
            className={clsx(
                'w-full',
                'h-screen',
                'min-h-[36px]',
                'relative',
                'select-none',
                'flex',
                'flex-col',
                'items-center',
                anchor === 'bottom' ? 'justify-end' : 'justify-start'
            )}
        >
            {renderContent()}
        </div>
    );
};
