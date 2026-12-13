import { errorId, type FieldProps, type TimePicker } from '@halogenhq/core';
import { controlState } from '@/components/fields/control-state';
import { TimeControl } from '@/components/fields/date-time-picker';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';

/**
 * A time of day, `HH:MM:SS`, or with `withoutSeconds`, `HH:MM`, which no time zone shifts. The designed input types and
 * steps each part, or with a `minutesStep`, lists the times it allows within `minTime` and `maxTime`, and `native` shows
 * the browser's input instead. An empty input writes `null`. The store keeps the record's own value until the user
 * changes the input, so that saving another field keeps its seconds.
 */
export function TimePickerField(props: FieldProps<TimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, readOnly, withoutSeconds } = component;
    const time = typeof value === 'string' && value !== '' ? value : null;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {component.native ? (
                <Input
                    id={id}
                    name={name}
                    type="time"
                    step={withoutSeconds ? 60 : 1}
                    min={component.minTime?.slice(0, withoutSeconds ? 5 : 8)}
                    max={component.maxTime?.slice(0, withoutSeconds ? 5 : 8)}
                    value={time?.slice(0, withoutSeconds ? 5 : 8) ?? ''}
                    required={required}
                    disabled={disabled}
                    readOnly={readOnly ?? undefined}
                    onChange={(event) => onChange(event.target.value === '' ? null : event.target.value)}
                    onBlur={onBlur}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                    className={cn('h-control w-fit dark:scheme-dark', controlState({ readOnly, disabled }))}
                />
            ) : (
                <TimeControl
                    component={component}
                    label={component.label}
                    id={id}
                    value={time}
                    onChange={onChange}
                    onBlur={onBlur}
                    describedBy={ariaDescribedBy}
                    invalid={!!error}
                    disabled={disabled}
                />
            )}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
