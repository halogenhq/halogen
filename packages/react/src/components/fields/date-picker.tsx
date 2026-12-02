import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { DatePicker, FieldProps } from '@/types';

/** A calendar date, which is the same `YYYY-MM-DD` in the browser and on the wire, whatever the time zone. */
export function DatePickerField({ component, value, error }: FieldProps<DatePicker>) {
    const { name, label, required, helperText, minDate, maxDate } = component;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input
                id={name}
                name={name}
                type="date"
                required={required}
                min={minDate ?? undefined}
                max={maxDate ?? undefined}
                defaultValue={typeof value === 'string' ? value.slice(0, 10) : ''}
                aria-invalid={!!error}
                className="dark:scheme-dark"
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** An empty input sends `null`. */
export function transform(_component: DatePicker, value: FormDataConvertible) {
    return typeof value === 'string' && value !== '' ? value : null;
}
