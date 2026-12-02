import type { FormDataConvertible } from '@inertiajs/core';
import { useState } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { DateTimePicker, FieldProps } from '@/types';

/**
 * An instant shows in the browser's local time, next to the name of its time zone at that time, and
 * goes back as an ISO string in UTC. A date without a time is the same `YYYY-MM-DD` on both sides.
 *
 * The visible input has no name: a hidden input carries the wire value, which stays the record's own
 * while the user doesn't change the input, so that saving another field keeps the stored precision.
 */
export function DateTimePickerField({ component, value, error }: FieldProps<DateTimePicker>) {
    const { name, label, required, helperText, withoutTime } = component;
    const original = typeof value === 'string' ? value : '';
    const initial = withoutTime ? date(original) : local(original);
    const [input, setInput] = useState(initial);
    const wire = input === initial ? (initial === '' ? '' : original) : toWire(input, !!withoutTime);
    const zone = withoutTime ? null : timeZone(input);

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <div className="flex items-center gap-2">
                <Input
                    id={name}
                    type={withoutTime ? 'date' : 'datetime-local'}
                    step={withoutTime ? undefined : 1}
                    required={required}
                    value={input}
                    onChange={(event) => setInput(event.target.value)}
                    aria-invalid={!!error}
                    aria-describedby={zone ? `${name}-time-zone` : undefined}
                    className="dark:scheme-dark"
                />
                {zone && (
                    <span
                        id={`${name}-time-zone`}
                        title={zone.name}
                        className="shrink-0 text-sm whitespace-nowrap text-muted-foreground"
                    >
                        {zone.offset}
                    </span>
                )}
            </div>
            <input type="hidden" name={name} value={wire} />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** An empty input sends `null`. */
export function transform(_component: DateTimePicker, value: FormDataConvertible) {
    return typeof value === 'string' && value !== '' ? value : null;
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
