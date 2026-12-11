import type { FusedGroup, ResponsiveCount } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { FieldLegend, FieldSet } from '@/components/ui/field';

/**
 * Fields fused into one control under the group's label: their controls join into one box on one row, each named by
 * its own label for screen readers alone, and their errors show under the box together (the `fused-group` pattern).
 * Each field still reads its own error from its control, through `aria-describedby`, so the list under the box is for
 * sighted users.
 */
export function FusedGroupLayout({
    component,
    errors,
    children,
}: {
    component: FusedGroup;
    /** The errors of the group's fields, in their order. */
    errors: string[];
    children: ReactNode;
}) {
    return (
        // A fieldset's legend sits outside its flex gap, so the legend's own margin keeps the box a field's label gap
        // below it, level with the inputs of the fields beside the group.
        <FieldSet className="min-w-0 gap-2">
            <FieldLegend variant="label" className="mb-2">
                {component.label}
            </FieldLegend>
            <div data-slot="fused-group" className="fused-group [&_[data-slot=field-error]]:sr-only">
                {children}
            </div>
            {errors.length > 0 && (
                <ul aria-hidden="true" className="flex flex-col gap-1 text-sm text-destructive">
                    {errors.map((error) => (
                        <li key={error}>{error}</li>
                    ))}
                </ul>
            )}
        </FieldSet>
    );
}

/**
 * The columns of a fused group's one row at every width: the most that its `columns` names at any size, or one per
 * field. A fused control never steps down with its container; it stacks instead where one row can't hold it.
 */
export function rowColumns(group: FusedGroup): ResponsiveCount {
    const counts = Object.values(group.columns ?? {}).filter((count): count is number => typeof count === 'number');
    return { default: counts.length > 0 ? Math.max(...counts) : group.children.length };
}
