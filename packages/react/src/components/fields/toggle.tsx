import type { FormDataConvertible } from '@inertiajs/core';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import type { FieldProps } from '@/types';

export default function Toggle({ name, label, helperText, value, error }: FieldProps) {
    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            <Checkbox id={name} name={name} defaultChecked={value === true} aria-invalid={!!error} />
            <FieldContent>
                <FieldLabel htmlFor={name}>{label}</FieldLabel>
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
                <FieldError>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}

/** An unchecked box submits nothing, so the field always sends a boolean. */
export function transform(value: FormDataConvertible) {
    return value === 'on' || value === true;
}
