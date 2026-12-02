import { useState } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { descriptionId, errorId, numberValue } from '@/lib/form-store';
import type { FieldProps, NumberInput } from '@/types';

/**
 * A number input whose value is a JSON number, or `null` when it is empty. An integer steps by 1 unless the field
 * sets a step, and a decimal takes any value without one. The input keeps the text as typed, such as `1.50`.
 */
export function NumberInputField(props: FieldProps<NumberInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, placeholder, helperText, integer, min, max, step } = component;
    const [text, setText] = useState(() => (value == null ? '' : String(value)));
    const [shown, setShown] = useState(value);

    // A value that the input didn't write, such as a reset one, replaces its text.
    if (shown !== value) {
        setShown(value);
        setText(value == null ? '' : String(value));
    }

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            <Input
                id={id}
                name={name}
                type="number"
                inputMode={integer ? 'numeric' : 'decimal'}
                required={required}
                disabled={disabled}
                placeholder={placeholder ?? undefined}
                min={min}
                max={max}
                step={step ?? (integer ? 1 : 'any')}
                value={text}
                onChange={(event) => {
                    const next = numberValue(event.target.value);
                    setText(event.target.value);
                    setShown(next);
                    onChange(next);
                }}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
            />
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
