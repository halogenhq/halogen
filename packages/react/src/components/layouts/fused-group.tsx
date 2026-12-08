import type { FusedGroup } from '@halogenhq/core';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { FieldLegend, FieldSet } from '@/components/ui/field';

/**
 * Fields fused into one control under the group's label: their controls join into one box, each named by its own label
 * for screen readers alone, and their errors show under the box together. Each field still reads its own error from
 * its control, through `aria-describedby`, so the list under the box is for sighted users.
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
            <div
                data-slot="fused-group"
                className={cn(
                    // Each control drops its own corners and shadow, and the ones after the first overlap the border
                    // before them, so that the box shows one border around all of them.
                    '[&_[data-slot=field-error]]:sr-only',
                    '[&_[data-slot=input-group]]:rounded-none [&_[data-slot=input-group]]:shadow-none',
                    '[&_[data-slot=input]]:rounded-none [&_[data-slot=input]]:shadow-none',
                    '[&_[data-slot=select-trigger]]:rounded-none [&_[data-slot=select-trigger]]:shadow-none',
                    '[&_[data-slot=grid]]:gap-0 [&_[data-slot=grid]>*+*]:-ms-px [&_[data-slot=grid]>*]:relative [&_[data-slot=grid]>*]:focus-within:z-10',
                    'overflow-hidden rounded-md shadow-xs',
                )}
            >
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
