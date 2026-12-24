import { isBuiltin, type DateRangePicker } from '@halogenhq/core';
import { FieldLegend, FieldSet } from '@/components/ui/field';

// Placeholders of what loads from a chunk of its own, as high as what they stand in for.
export function ControlPlaceholder() {
    return <div aria-hidden="true" className="h-8 animate-pulse rounded-lg border border-input bg-muted/40" />;
}

export function RangeFieldPlaceholder({ component }: { component: DateRangePicker }) {
    return (
        <FieldSet className="gap-2">
            <FieldLegend variant="label" className={component.hiddenLabel ? 'sr-only' : undefined}>
                {component.label}
            </FieldLegend>
            <div aria-hidden="true" className="flex flex-wrap items-start gap-x-3 gap-y-2">
                {component.children.map(
                    (child) =>
                        isBuiltin(child) &&
                        child.component === 'DateTimePicker' && (
                            <div key={child.name} className="flex min-w-40 flex-col gap-1.5">
                                <span className="flex min-h-5 items-center text-sm font-medium">{child.label}</span>
                                <ControlPlaceholder />
                            </div>
                        ),
                )}
            </div>
        </FieldSet>
    );
}
