import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import type { FieldProps, Radio } from '@/types';

/** Radio buttons under the field's label, stacked or, when `inline`, in a row. */
export function RadioField({ component, value, error }: FieldProps<Radio>) {
    const { name, label, required, helperText, inline } = component;
    const options = component.options ?? [];

    return (
        <FieldSet data-invalid={!!error}>
            <FieldLegend id={`${name}-legend`} variant="label">
                {label}
            </FieldLegend>
            <RadioGroup
                name={name}
                required={required}
                defaultValue={toKey(value)}
                aria-labelledby={`${name}-legend`}
                aria-invalid={!!error}
                className={inline ? 'flex flex-wrap gap-x-6 gap-y-3' : undefined}
            >
                {options.map((option, index) => {
                    const id = `${name}-${index}`;
                    return (
                        <Field key={option.value} orientation="horizontal" className="w-auto">
                            <RadioGroupItem id={id} value={option.value} aria-invalid={!!error} />
                            <FieldLabel htmlFor={id} className="font-normal">
                                {option.label}
                            </FieldLabel>
                        </Field>
                    );
                })}
            </RadioGroup>
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </FieldSet>
    );
}

/** No checked button submits nothing, so the field sends `null`, as a select with no choice does. */
export function transform(_component: Radio, value: FormDataConvertible) {
    return value === '' || value === undefined ? null : value;
}

function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
}
