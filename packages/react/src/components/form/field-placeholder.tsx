import { isBuiltin, type DateRangePicker } from '@halogenhq/core';
import { use } from 'react';
import { LabelsInside } from '@/components/fields/field-label';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

const BOX = 'h-8 rounded-lg';

// Placeholders of what loads from a chunk of its own, as high as what they stand in for.
export function ControlPlaceholder() {
    return <Skeleton aria-hidden="true" className={BOX} />;
}

// A control's that draws its label inside its box.
export function LabelledPlaceholder({ label }: { label: string }) {
    return (
        <Skeleton className={cn(BOX, 'flex items-center ps-2 pe-37 text-sm font-medium whitespace-nowrap')}>
            {label}
        </Skeleton>
    );
}

export function RangeFieldPlaceholder({ component }: { component: DateRangePicker }) {
    const labelsInside = use(LabelsInside);
    return (
        <FieldSet className="gap-2">
            <FieldLegend variant="label" className={component.hiddenLabel ? 'sr-only' : undefined}>
                {component.label}
            </FieldLegend>
            <div aria-hidden="true" className="flex flex-wrap items-start gap-x-3 gap-y-2">
                {component.children.map(
                    (child) =>
                        isBuiltin(child) &&
                        child.component === 'DateTimePicker' &&
                        (labelsInside ? (
                            <LabelledPlaceholder key={child.name} label={child.label} />
                        ) : (
                            <div key={child.name} className="flex min-w-40 flex-col gap-1.5">
                                <span className="flex min-h-5 items-center text-sm font-medium">{child.label}</span>
                                <ControlPlaceholder />
                            </div>
                        )),
                )}
            </div>
        </FieldSet>
    );
}
