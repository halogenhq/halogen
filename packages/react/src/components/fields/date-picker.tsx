import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { descriptionId, errorId } from '@/lib/form-store';
import type { DatePicker, FieldProps } from '@/types';

/**
 * A calendar date, which is the same `YYYY-MM-DD` in the browser and on the wire, whatever the time zone. An empty
 * input is `null`.
 */
export function DatePickerField(props: FieldProps<DatePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, helperText, minDate, maxDate } = component;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            <Input
                id={id}
                name={name}
                type="date"
                required={required}
                disabled={disabled}
                min={minDate ?? undefined}
                max={maxDate ?? undefined}
                value={typeof value === 'string' ? value.slice(0, 10) : ''}
                onChange={(event) => onChange(event.target.value === '' ? null : event.target.value)}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className="dark:scheme-dark"
            />
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
