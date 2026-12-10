import { Progress, ProgressIndicator, ProgressTrack } from '@ui-sdk/react/progress';

/**
 * A thin bar of a task's progress, from 0 to 100, on UI SDK's Progress: named by `label`, and read as `valueText`
 * where the percentage says too little. The indicator sets its own width; the bar takes its width from `className`.
 */
export function ProgressBar({
    value,
    label,
    valueText,
    className,
}: {
    value: number;
    label: string;
    valueText?: string;
    className?: string;
}) {
    return (
        <Progress
            value={value}
            aria-label={label}
            getValueLabel={valueText === undefined ? undefined : () => valueText}
            className={className}
        >
            <ProgressTrack className="h-1.5 w-full overflow-hidden rounded-full bg-muted">
                <ProgressIndicator className="h-full bg-primary transition-[width] duration-(--duration-fast)" />
            </ProgressTrack>
        </Progress>
    );
}
