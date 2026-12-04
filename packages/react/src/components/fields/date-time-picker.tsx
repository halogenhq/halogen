import { useState, type ChangeEvent } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { Icon } from '@/components/icon';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { descriptionId, errorId } from '@/lib/form-store';
import type { DateTimePicker, FieldProps } from '@/types';

/**
 * An instant shows in the field's `timezone`, or else the browser's, next to the zone's offset at that time, and is an
 * ISO string in UTC in the store. With `withoutSeconds`, the input picks hours and minutes only. A date without a time,
 * which is what a date picker writes, is the same `YYYY-MM-DD` on both sides, and so is a wall time, which
 * `withoutTimezone` picks, as `YYYY-MM-DDTHH:mm:ss` without an offset. An empty input is `null`. An instant's bounds
 * are the start and the end of their dates in UTC, and a wall time's those of its own dates.
 *
 * The store keeps the record's own value until the user changes the input, so that saving another field keeps the
 * stored precision.
 */
export function DateTimePickerField(props: FieldProps<DateTimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, helperText, withoutTime, minDate, maxDate, readOnly, prefixIcon, suffixIcon } = component;
    const zoneless = !!(withoutTime || component.withoutTimezone);
    const zone = component.timezone ?? undefined;
    const length = component.withoutSeconds ? 16 : 19;
    const wire = typeof value === 'string' ? value : '';
    const show = (text: string) =>
        withoutTime ? date(text) : zoneless ? wallTimeText(text, length) : local(text, zone, length);
    const bound = (day: string, time: string) =>
        withoutTime ? day : zoneless ? `${day}T${time}`.slice(0, length) : local(`${day}T${time}Z`, zone, length);
    const [input, setInput] = useState(() => show(wire));
    const [shown, setShown] = useState(wire);
    const offset = zoneless ? null : timeZone(input, zone);
    const zoneId = offset ? `${id}-time-zone` : undefined;

    // A value that the input didn't write, such as a reset one, replaces what it shows.
    if (shown !== wire) {
        setShown(wire);
        setInput(show(wire));
    }

    const control = {
        id,
        name,
        type: withoutTime ? 'date' : 'datetime-local',
        step: withoutTime ? undefined : component.withoutSeconds ? 60 : 1,
        min: minDate ? bound(minDate, '00:00:00') : undefined,
        max: maxDate ? bound(maxDate, '23:59:59') : undefined,
        required,
        disabled,
        readOnly: readOnly ?? undefined,
        value: input,
        onChange: (event: ChangeEvent<HTMLInputElement>) => {
            const next = toWire(event.target.value, zoneless, zone);
            setInput(event.target.value);
            setShown(next);
            onChange(next === '' ? null : next);
        },
        onBlur,
        'aria-invalid': !!error,
        'aria-describedby': [zoneId, ariaDescribedBy].filter(Boolean).join(' ') || undefined,
        className: 'dark:scheme-dark',
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div className="flex items-center gap-2">
                {prefixIcon || suffixIcon ? (
                    <InputGroup aria-disabled={disabled || undefined}>
                        <InputGroupInput {...control} />
                        {prefixIcon && (
                            <InputGroupAddon align="inline-start">
                                <Icon name={prefixIcon} aria-hidden="true" />
                            </InputGroupAddon>
                        )}
                        {suffixIcon && (
                            <InputGroupAddon align="inline-end">
                                <Icon name={suffixIcon} aria-hidden="true" />
                            </InputGroupAddon>
                        )}
                    </InputGroup>
                ) : (
                    <Input {...control} />
                )}
                {offset && (
                    <span
                        id={zoneId}
                        title={offset.name}
                        className="shrink-0 text-sm whitespace-nowrap text-muted-foreground"
                    >
                        {offset.offset}
                    </span>
                )}
            </div>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/**
 * The wire value of what the input shows: a date or a wall time itself when `zoneless`, or else the wall time in `zone`
 * as an instant in UTC.
 */
function toWire(input: string, zoneless: boolean, zone: string | undefined) {
    if (input === '' || zoneless) return input;
    const at = instant(input, zone);
    return Number.isNaN(at) ? input : new Date(at).toISOString();
}

/** `2026-12-02` for a date, or for an instant, its date in UTC, where a date without a time is stored. */
function date(value: string) {
    return /^\d{4}-\d{2}-\d{2}/.test(value) ? value.slice(0, 10) : '';
}

/** `2026-12-02T17:00` for a wall time, cut to `length` characters, or `''` for text that isn't one. */
function wallTimeText(value: string, length: number) {
    return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/.test(value) ? value.slice(0, length) : '';
}

/** `2026-12-02T17:00:00` for an instant that is 17:00 in `zone`, cut to `length` characters, or `''` for no instant. */
function local(value: string, zone: string | undefined, length: number) {
    const at = Date.parse(value);
    return value === '' || Number.isNaN(at) ? '' : wallTime(at, zone).slice(0, length);
}

/** The wall time in `zone`, or else the browser's time zone, of the instant `at`, as `YYYY-MM-DDTHH:mm:ss`. */
function wallTime(at: number, zone: string | undefined) {
    const format = new Intl.DateTimeFormat('en-US', {
        timeZone: zone,
        hourCycle: 'h23',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
    });
    const parts = Object.fromEntries(format.formatToParts(at).map((part) => [part.type, part.value]));
    return `${parts.year.padStart(4, '0')}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}:${parts.second}`;
}

/** How far `zone`'s wall clock is ahead of UTC at the instant `at`, in milliseconds. */
function zoneOffset(at: number, zone: string | undefined) {
    const second = Math.floor(at / 1000) * 1000;
    return Date.parse(`${wallTime(second, zone)}Z`) - second;
}

/**
 * The instant whose wall time in `zone` is `wall`, such as `2026-12-02T17:00`. The offset is taken again at the
 * instant first found, so that a wall time across a daylight saving change lands on the zone's offset there.
 */
function instant(wall: string, zone: string | undefined) {
    const asUtc = Date.parse(`${wall}Z`);
    if (Number.isNaN(asUtc)) return Number.NaN;
    return asUtc - zoneOffset(asUtc - zoneOffset(asUtc, zone), zone);
}

/**
 * The time zone, `zone` or else the browser's, such as `Asia/Ho_Chi_Minh`, and its offset at the wall time `input` in
 * it, or now, such as `GMT+7`.
 */
function timeZone(input: string, zone: string | undefined) {
    const parsed = input === '' ? Number.NaN : instant(input, zone);
    const format = new Intl.DateTimeFormat(undefined, { timeZone: zone, timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(parsed) ? Date.now() : parsed);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    const name = zone ?? format.resolvedOptions().timeZone;
    return { name, offset: offset ?? name };
}
