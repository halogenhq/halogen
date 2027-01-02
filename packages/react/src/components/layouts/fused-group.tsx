import type { FusedGroup } from '@halogenhq/core';
import { describedBy, groupField } from '@halogenhq/core/form-control';
import { useId, type ReactNode } from 'react';
import { Placeholder } from '@/components/columns/placeholder';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { FieldSet } from '@/components/ui/field';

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
    const id = useId();
    const field = groupField(component, readOnly);
    return (
        <FieldSet className="min-w-0 gap-2" aria-describedby={describedBy(field, id)}>
            <FieldHeading component={field} id={id} legendId={`${id}-legend`} />
            {readOnly && blank ? (
                <p className="text-sm">
                    <Placeholder />
                </p>
            ) : (
                <div data-slot="fused-group" className="fused-group [&_[data-slot=field-error]]:sr-only">
                    {children}
                </div>
            )}
            <FieldHelperText component={field} id={id} />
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
