import { useState } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { descriptionId, errorId } from '@/lib/form-store';
import type { DateTimePicker, FieldProps } from '@/types';

/**
 * An instant shows in the browser's local time, next to the name of its time zone at that time, and is an ISO
 * string in UTC in the store. A date without a time, which is what a date picker writes, is the same `YYYY-MM-DD` on
 * both sides, and an empty input is `null`. An instant's bounds are the start and the end of their dates in UTC.
 *
 * The store keeps the record's own value until the user changes the input, so that saving another field keeps the
 * stored precision.
 */
export function DateTimePickerField(props: FieldProps<DateTimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, helperText, withoutTime, minDate, maxDate } = component;
    const wire = typeof value === 'string' ? value : '';
    const show = (instant: string) => (withoutTime ? date(instant) : local(instant));
    const [input, setInput] = useState(() => show(wire));
    const [shown, setShown] = useState(wire);
    const zone = withoutTime ? null : timeZone(input);
    const zoneId = zone ? `${id}-time-zone` : undefined;

    // A value that the input didn't write, such as a reset one, replaces what it shows.
    if (shown !== wire) {
        setShown(wire);
        setInput(show(wire));
    }

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            <div className="flex items-center gap-2">
                <Input
                    id={id}
                    name={name}
                    type={withoutTime ? 'date' : 'datetime-local'}
                    step={withoutTime ? undefined : 1}
                    min={minDate ? (withoutTime ? minDate : local(`${minDate}T00:00:00Z`)) : undefined}
                    max={maxDate ? (withoutTime ? maxDate : local(`${maxDate}T23:59:59Z`)) : undefined}
                    required={required}
                    disabled={disabled}
                    value={input}
                    onChange={(event) => {
                        const next = toWire(event.target.value, !!withoutTime);
                        setInput(event.target.value);
                        setShown(next);
                        onChange(next === '' ? null : next);
                    }}
                    onBlur={onBlur}
                    aria-invalid={!!error}
                    aria-describedby={[zoneId, ariaDescribedBy].filter(Boolean).join(' ') || undefined}
                    className="dark:scheme-dark"
                />
                {zone && (
                    <span
                        id={zoneId}
                        title={zone.name}
                        className="shrink-0 text-sm whitespace-nowrap text-muted-foreground"
                    >
                        {zone.offset}
                    </span>
                )}
            </div>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** The wire value of what the input shows: the date itself, or the local time as an instant in UTC. */
function toWire(input: string, withoutTime: boolean) {
    if (input === '' || withoutTime) return input;
    const date = new Date(input);
    return Number.isNaN(date.getTime()) ? input : date.toISOString();
}

/** `2026-12-02` for a date, or for an instant, its date in UTC, where a date without a time is stored. */
function date(value: string) {
    return /^\d{4}-\d{2}-\d{2}/.test(value) ? value.slice(0, 10) : '';
}

/** `2026-12-02T17:00:00` for an instant that is 17:00 in the browser's time zone. */
function local(value: string) {
    if (value === '') return '';
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return '';
    return new Date(date.getTime() - date.getTimezoneOffset() * 60_000).toISOString().slice(0, 19);
}

/** The browser's time zone, such as `Asia/Ho_Chi_Minh`, and its offset at the local time `input`, or now, such as `GMT+7`. */
function timeZone(input: string) {
    const at = input === '' ? new Date() : new Date(input);
    const format = new Intl.DateTimeFormat(undefined, { timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(at.getTime()) ? new Date() : at);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    const name = format.resolvedOptions().timeZone;
    return { name, offset: offset ?? name };
}
