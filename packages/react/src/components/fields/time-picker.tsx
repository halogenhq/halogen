import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { descriptionId, errorId } from '@/lib/form-store';
import type { FieldProps, TimePicker } from '@/types';

/**
 * The browser's time input, which shows the time of day as `HH:MM:SS`, or with `withoutSeconds`, as `HH:MM`, and
 * writes it as it shows it. No time zone shifts it. An empty input writes `null`. The store keeps the record's own
 * value until the user changes the input, so that saving another field keeps its seconds.
 */
export function TimePickerField(props: FieldProps<TimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, helperText, readOnly, withoutSeconds } = component;
    const time = typeof value === 'string' ? value.slice(0, withoutSeconds ? 5 : 8) : '';

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Input
                id={id}
                name={name}
                type="time"
                step={withoutSeconds ? 60 : 1}
                value={time}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
                onChange={(event) => onChange(event.target.value === '' ? null : event.target.value)}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className="w-fit dark:scheme-dark"
            />
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
