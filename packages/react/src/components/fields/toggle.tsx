import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import type { FieldProps, Toggle } from '@/types';

/** A switch with its label inline, beside it. */
export function ToggleField({ component, value, error }: FieldProps<Toggle>) {
    const { name, label, helperText } = component;

    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            <Switch id={name} name={name} defaultChecked={value === true} aria-invalid={!!error} />
            <FieldContent>
                <FieldLabel htmlFor={name}>{label}</FieldLabel>
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
                <FieldError>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}

/** An off switch submits nothing, so the field always sends a boolean. */
export function transform(_component: Toggle, value: FormDataConvertible) {
    return value === 'on' || value === true;
}
