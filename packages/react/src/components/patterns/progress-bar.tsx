import { type Color, colorClass } from '@halogenhq/core';
import { Progress, ProgressIndicator, ProgressTrack } from '@ui-sdk/react/progress';
import { cn } from '@/lib/cn';

// A thin bar on UI SDK's Progress, of a task's progress in percent or of `value` toward `max`: named by `label`, and
// read as `valueText` where the percentage says too little. The bar takes its width from `className`.
export function ProgressBar({
    value,
    max,
    label,
    valueText,
    color,
    className,
}: {
    value: number;
    max?: number;
    label: string;
    valueText?: string;
    color?: Color;
    className?: string;
}) {
    return (
        <Progress
            value={value}
            max={max}
            aria-label={label}
            getValueLabel={valueText === undefined ? undefined : () => valueText}
            className={className}
        >
            <BarTrack color={color} className="w-full" />
        </Progress>
    );
}

export function BarTrack({ color, className }: { color?: Color; className?: string }) {
    return (
        <ProgressTrack className={cn('progress-track h-1.5 overflow-hidden rounded-full bg-border', className)}>
            <ProgressIndicator
                className="h-full bg-primary transition-all duration-(--duration-fast)"
                style={color && { backgroundColor: colorClass(color, 'chart') }}
            />
        </ProgressTrack>
    );
}
