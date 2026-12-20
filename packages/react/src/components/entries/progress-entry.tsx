import type { ProgressEntry } from '@halogenhq/core';
import { ProgressFigure } from '@/components/columns/progress-column';

export function ProgressEntryContent({
    component,
    value,
    maxValue,
}: {
    component: ProgressEntry;
    value: unknown;
    maxValue?: unknown;
}) {
    return (
        <div className="flex text-sm text-foreground">
            <ProgressFigure
                format={component}
                value={value}
                max={maxValue ?? component.maxValue}
                label={component.label}
                placeholder={component.placeholder}
                className="w-32"
            />
        </div>
    );
}
