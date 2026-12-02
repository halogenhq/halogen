import type { FormDataConvertible } from '@inertiajs/core';
import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import type { Checkbox, FieldProps } from '@/types';

/**
 * A checkbox with its label beside it. Only an `accepted` checkbox is required in the browser: a required one may
 * still be left unchecked, since `false` is a value.
 */
export function CheckboxField({ component, value, error }: FieldProps<Checkbox>) {
    const { name, label, helperText, accepted } = component;

    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            <CheckboxControl
                id={name}
                name={name}
                defaultChecked={value === true}
                required={accepted}
                aria-invalid={!!error}
                aria-describedby={helperText ? `${name}-description` : undefined}
            />
            <FieldContent>
                <FieldLabel htmlFor={name}>{label}</FieldLabel>
                {helperText && <FieldDescription id={`${name}-description`}>{helperText}</FieldDescription>}
                <FieldError>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}

/** An unchecked box submits nothing, so the field always sends a boolean. */
export function transform(_component: Checkbox, value: FormDataConvertible) {
    return value === 'on' || value === true;
}
