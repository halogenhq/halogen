import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { DateTimePicker, FieldProps } from '@/types';

/**
 * The input shows the browser's local time, and names its time zone, since the record stores an
 * instant and the wire carries it as an ISO string.
 */
export function DateTimePickerField({ component, value, error }: FieldProps<DateTimePicker>) {
    const { name, label, required, helperText } = component;
    const zone = timeZone(value);

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <div className="flex items-center gap-2">
                <Input
                    id={name}
                    name={name}
                    type="datetime-local"
                    step={1}
                    required={required}
                    defaultValue={local(value)}
                    aria-invalid={!!error}
                    aria-describedby={`${name}-time-zone`}
                    className="dark:scheme-dark"
                />
                <span
                    id={`${name}-time-zone`}
                    title={zone.name}
                    className="shrink-0 text-sm whitespace-nowrap text-muted-foreground"
                >
                    {zone.offset}
                </span>
            </div>
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** An empty input sends `null`, and a filled one the instant as an ISO string in UTC. */
export function transform(_component: DateTimePicker, value: FormDataConvertible) {
    if (typeof value !== 'string' || value === '') return null;
    const date = new Date(value);
    return Number.isNaN(date.getTime()) ? value : date.toISOString();
}

/** `2026-12-02T17:00:00` for an instant that is 17:00 in the browser's time zone. */
function local(value: unknown) {
    if (typeof value !== 'string' || value === '') return '';
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return '';
    return new Date(date.getTime() - date.getTimezoneOffset() * 60_000).toISOString().slice(0, 19);
}

/** The browser's time zone, such as `Asia/Ho_Chi_Minh`, and its offset at `value`, or now, such as `GMT+7`. */
function timeZone(value: unknown) {
    const at = typeof value === 'string' ? new Date(value) : new Date();
    const format = new Intl.DateTimeFormat(undefined, { timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(at.getTime()) ? new Date() : at);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    const name = format.resolvedOptions().timeZone;
    return { name, offset: offset ?? name };
}
