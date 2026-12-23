import type { FusedGroup, ResponsiveCount } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { Placeholder } from '@/components/columns/placeholder';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';

// Each field reads its own error from its control, through `aria-describedby`, so the list of errors under the box is
// for sighted users. Read-only, the group is one value, so a group without any shows one placeholder.
export function FusedGroupLayout({
    component,
    errors,
    readOnly = false,
    blank = false,
    children,
}: {
    component: FusedGroup;
    // In the fields' order.
    errors: string[];
    readOnly?: boolean;
    // Whether none of the fields has a value.
    blank?: boolean;
    children: ReactNode;
}) {
    return (
        // A fieldset's legend sits outside its flex gap, so the legend's own margin keeps the box a field's label gap
        // below it, level with the inputs of the fields beside the group.
        <FieldSet className="min-w-0 gap-2">
            <FieldLegend variant="label" className={cn('mb-2', readOnly && ENTRY_LABEL)}>
                {component.label}
            </FieldLegend>
            {readOnly && blank ? (
                <p className="text-sm">
                    <Placeholder />
                </p>
            ) : (
                <div data-slot="fused-group" className="fused-group [&_[data-slot=field-error]]:sr-only">
                    {children}
                </div>
            )}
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

// The most columns that the group's `columns` names at any size, or one per field. A fused control never steps down
// with its container; it stacks instead where one row can't hold it.
export function rowColumns(group: FusedGroup): ResponsiveCount {
    const counts = Object.values(group.columns ?? {}).filter((count): count is number => typeof count === 'number');
    return { default: counts.length > 0 ? Math.max(...counts) : group.children.length };
}
