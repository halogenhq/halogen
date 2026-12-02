import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { FieldProps, NumberInput } from '@/types';

/** A number input. An integer steps by 1 unless the field sets a step, and a decimal takes any value without one. */
export function NumberInputField({ component, value, error }: FieldProps<NumberInput>) {
    const { name, label, required, placeholder, helperText, integer, min, max, step } = component;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input
                id={name}
                name={name}
                type="number"
                inputMode={integer ? 'numeric' : 'decimal'}
                required={required}
                placeholder={placeholder ?? undefined}
                min={min}
                max={max}
                step={step ?? (integer ? 1 : 'any')}
                defaultValue={typeof value === 'number' || typeof value === 'string' ? value : ''}
                aria-invalid={!!error}
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/**
 * The input's text goes as a JSON number, and an empty input as `null`. Text that isn't a number, or an integer
 * that a double can't hold exactly, goes as typed, so that the server checks or decodes it exactly.
 */
export function transform(_component: NumberInput, value: FormDataConvertible) {
    if (typeof value !== 'string') return value;
    const text = value.trim();
    if (text === '') return null;
    const number = Number(text);
    return Number.isFinite(number) && (!Number.isInteger(number) || Number.isSafeInteger(number)) ? number : value;
}
