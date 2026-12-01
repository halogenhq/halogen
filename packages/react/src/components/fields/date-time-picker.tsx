import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { DateTimePicker, FieldProps } from '@/types';

export function DateTimePickerField({ component, value, error }: FieldProps<DateTimePicker>) {
    const { name, label, required, helperText } = component;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input
                id={name}
                name={name}
                type="datetime-local"
                required={required}
                defaultValue={local(value)}
                aria-invalid={!!error}
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** The input shows local time, and the wire carries an ISO string or `null`. */
export function transform(_component: DateTimePicker, value: FormDataConvertible) {
    return typeof value === 'string' && value !== '' ? new Date(value).toISOString() : null;
}

function local(value: unknown) {
    if (typeof value !== 'string' || value === '') return '';
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return '';
    return new Date(date.getTime() - date.getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
}
