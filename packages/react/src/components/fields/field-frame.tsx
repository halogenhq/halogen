import { errorId, type FieldBase } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import type { ReactNode } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError, FieldSet } from '@/components/ui/field';

type Props = {
    component: FieldBase;
    id: string;
    value: FormDataConvertible;
    error?: string;
    disabled?: boolean;
    // The control draws the label in its box.
    labelInside?: boolean;
    // The control is a group, which a legend names under the id `<id>-legend`.
    group?: boolean;
    children: ReactNode;
};

// What a field draws around a control whose code loads on its own, so that its words and its error keep their place as
// the control arrives.
export function FieldFrame({ component, id, value, error, disabled, labelInside, group, children }: Props) {
    const content = (
        <>
            {!labelInside && (
                <FieldHeading component={component} id={id} legendId={group ? `${id}-legend` : undefined} />
            )}
            {children}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </>
    );
    // A fieldset is at least as wide as its content, so without `min-w-0` a joined row of buttons would widen the field
    // past its column rather than part.
    return group ? (
        <FieldSet data-invalid={!!error} className="min-w-0">
            {content}
        </FieldSet>
    ) : (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            {content}
        </Field>
    );
}
