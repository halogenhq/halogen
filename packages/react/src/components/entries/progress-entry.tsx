import type { ProgressEntry } from '@halogenhq/core';
import { ownMaxValue } from '@halogenhq/core/progress';
import { ProgressFigure } from '@/components/columns/progress-column';

export function ProgressEntryContent({
    component,
    value,
    values,
}: {
    component: ProgressEntry;
    value: unknown;
    values?: Readonly<Record<string, unknown>>;
}) {
    return (
        <div className="flex text-sm text-foreground">
            <ProgressFigure
                format={component}
                value={value}
                max={(values && ownMaxValue(values, component.name)) ?? component.maxValue}
                label={component.label}
                placeholder={component.placeholder}
                className="w-32"
            />
        </div>
    );
}
