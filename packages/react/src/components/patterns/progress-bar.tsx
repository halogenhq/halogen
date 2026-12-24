import { type Color, colorClass } from '@halogenhq/core';
import type { CSSProperties } from 'react';
import { Progress, ProgressIndicator, ProgressTrack } from '@/components/ui/progress';

// The registry's indicator is the primary's, so another colour takes its place in the bar alone.
const barStyle = (color?: Color) =>
    color ? ({ '--primary': colorClass(color, 'chart') } as CSSProperties) : undefined;

// A task's progress in percent, or `value` toward `max`: named by `label`, and read as `valueText` where the percentage
// says too little. The bar takes its width from `className`.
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
            style={barStyle(color)}
        />
    );
}

// The bar alone, inside a progress that names it.
export function BarTrack({ color, className }: { color?: Color; className?: string }) {
    return (
        <ProgressTrack className={className} style={barStyle(color)}>
            <ProgressIndicator />
        </ProgressTrack>
    );
}
