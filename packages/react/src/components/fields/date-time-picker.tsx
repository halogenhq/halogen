import { errorId, type DateTimePicker, type FieldProps, type TimePicker } from '@halogenhq/core';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerInput,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { TimeInput } from '@ui-sdk/react/time-input';
import { CalendarIcon } from 'lucide-react';
import { useMemo, useState, type ChangeEvent, type CSSProperties } from 'react';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/**
 * A date, a date and a time, or a wall time. An instant shows in the field's `timezone`, or else the panel's, next to
 * the zone's offset at that time, and is an ISO string in UTC in the store. A date without a time, which is what a date
 * picker writes, is the same `YYYY-MM-DD` on both sides, and so is a wall time, which `withoutTimezone` picks, as
 * `YYYY-MM-DDTHH:mm:ss` without an offset. An empty input is `null`.
 *
 * The designed picker types or picks the date in a calendar and the time beside it, and `native` shows the browser's
 * input instead. Either way, the store keeps the record's own value until the user changes it, so that saving another
 * field keeps the stored precision.
 */
export function DateTimePickerField(props: FieldProps<DateTimePicker>) {
    return props.component.native ? <NativeDateTimePicker {...props} /> : <DesignedDateTimePicker {...props} />;
}

function DesignedDateTimePicker(props: FieldProps<DateTimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const zone = usePickerZone(component);
    const [parts, change] = usePickerParts(component, value, onChange, zone);
    const offset = zoneNote(component, parts, zone, useFormattingLocale());
    const zoneId = offset ? `${id}-time-zone` : undefined;
    const describedBy = [zoneId, ariaDescribedBy].filter(Boolean).join(' ') || undefined;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {/* The date, the time and the zone sit in a row that wraps in a narrow column, such as an aside's. */}
            <div className="flex flex-wrap items-center gap-2">
                <CalendarPicker
                    component={component}
                    id={id}
                    label={component.label}
                    value={parts.date}
                    onChange={(date) => change({ ...parts, date })}
                    onBlur={onBlur}
                    describedBy={describedBy}
                    invalid={!!error}
                    disabled={disabled}
                    zone={zone}
                />
                {!component.withoutTime && (
                    <TimeControl
                        component={component}
                        label={component.label}
                        value={parts.time}
                        onChange={(time) => change({ ...parts, time })}
                        onBlur={onBlur}
                        describedBy={describedBy}
                        invalid={!!error}
                        disabled={disabled}
                    />
                )}
                {offset && <ZoneNote id={zoneId!} offset={offset} />}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** What a picker shows: the date, `YYYY-MM-DD`, and the time, `HH:MM:SS`, either of which may be empty. */
export type Parts = { date: string | null; time: string | null };

const MIDNIGHT = '00:00:00';

/** The zone that a picker shows its instants in: its own `timezone`, or else the panel's. */
export function usePickerZone(component: DateTimePicker) {
    const panelZone = useTimeZone();
    return component.timezone ?? panelZone;
}

/**
 * What a picker shows of its `value`, and the change that writes what it shows next. A date picked without a time takes
 * midnight until a time is picked. Without a date, the picker writes `null`, and a time it shows waits for one.
 */
export function usePickerParts(
    component: DateTimePicker,
    value: FieldProps<DateTimePicker>['value'],
    onChange: FieldProps<DateTimePicker>['onChange'],
    zone: string,
) {
    const wire = typeof value === 'string' ? value : '';
    const [parts, setParts] = useState(() => partsOf(wire, component, zone));
    const [shown, setShown] = useState(wire);

    // A value that the picker didn't write, such as a reset one, replaces what it shows.
    if (shown !== wire) {
        setShown(wire);
        setParts(partsOf(wire, component, zone));
    }

    const change = (next: Parts) => {
        const written = wireOf(next, component, zone);
        setParts(
            next.date !== null && next.time === null && !component.withoutTime ? { ...next, time: MIDNIGHT } : next,
        );
        if ((written ?? '') === shown) return;
        setShown(written ?? '');
        onChange(written);
    };
    return [parts, change] as const;
}

/**
 * The offset of the zone that an instant's picker shows `parts` in, written in `locale`, or `null` for a date or a wall
 * time.
 */
export function zoneNote(component: DateTimePicker, parts: Parts, zone: string, locale: string) {
    return component.withoutTime || component.withoutTimezone ? null : timeZone(wallOf(parts), zone, locale);
}

/** What a picker shows of the value `wire`, which it writes as `component` says, in `zone`. */
function partsOf(wire: string, component: DateTimePicker, zone: string): Parts {
    const wall = component.withoutTime
        ? date(wire)
        : component.withoutTimezone
          ? wallTimeText(wire, 19)
          : local(wire, zone, 19);
    if (wall === '') return { date: null, time: null };
    return { date: wall.slice(0, 10), time: component.withoutTime ? null : wall.slice(11, 19) };
}

/**
 * The value that a picker writes for `parts`: `null` without a date, and a date's time at midnight until one is picked.
 */
function wireOf({ date, time }: Parts, component: DateTimePicker, zone: string) {
    if (date === null) return null;
    if (component.withoutTime) return date;
    const wall = `${date}T${seconds(time ?? MIDNIGHT)}`;
    return component.withoutTimezone ? wall : new Date(instant(wall, zone)).toISOString();
}

/** `HH:MM:SS` of a time that may lack its seconds. */
function seconds(time: string) {
    return time.length === 5 ? `${time}:00` : time.slice(0, 8);
}

function wallOf({ date, time }: Parts) {
    return date === null ? '' : `${date}T${seconds(time ?? MIDNIGHT)}`;
}

type CalendarPickerProps = {
    component: DateTimePicker;
    id: string;
    label: string;
    value: string | null;
    onChange: (date: string | null) => void;
    onBlur?: () => void;
    describedBy?: string;
    invalid: boolean;
    disabled: boolean;
    zone: string;
};

/**
 * A date typed in the page's language or picked in the calendar that the button beside it opens. The calendar opens on
 * the field's `defaultFocusedDate` while it is empty, offers no date out of its bounds or among its `disabledDates`,
 * and closes on a pick unless `closeOnDateSelection` is off. Its prefix and suffix icons sit inside the input, which is
 * the schema's `inputWidth` wide at most.
 */
function CalendarPicker(props: CalendarPickerProps) {
    const { component, id, label, value, onChange, onBlur, describedBy, invalid, disabled, zone } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const controller = useMemo(() => createDatePickerController(), []);
    const { defaultFocusedDate: focused, prefixIcon, suffixIcon } = component;

    return (
        <DatePicker
            locale={locale}
            value={value}
            onValueChange={(next) => onChange(typeof next === 'string' ? next : null)}
            {...calendarProps(component, zone)}
            defaultMonth={(value ?? focused)?.slice(0, 7)}
            controller={controller}
            onOpenChangeComplete={(open) => open && value === null && focused && controller.focus(focused)}
            disabled={disabled}
            readOnly={component.readOnly ?? undefined}
        >
            <div className={DATE_BOX} style={inputWidth(component)}>
                {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" className={cn(AFFIX, 'start-2.5')} />}
                <DatePickerInput
                    id={id}
                    required={component.required}
                    onBlur={onBlur}
                    aria-invalid={invalid}
                    aria-describedby={describedBy}
                    className={cn(
                        INPUT,
                        prefixIcon && 'ps-8',
                        suffixIcon ? 'pe-14' : 'pe-9',
                        controlState({ readOnly: component.readOnly }),
                    )}
                />
                {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" className={cn(AFFIX, 'end-8')} />}
                <DatePickerTrigger
                    aria-label={t('forms.fields.date.choose', { label })}
                    render={
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            className="absolute end-1.5 top-1/2 -translate-y-1/2 text-muted-foreground"
                        />
                    }
                >
                    <CalendarIcon aria-hidden="true" />
                </DatePickerTrigger>
            </div>
            <DatePickerContent className={POPUP}>
                <CalendarMonths />
            </DatePickerContent>
        </DatePicker>
    );
}

/** What the calendar of `component` takes: its bounds, its unavailable dates, its first day and today's zone. */
export function calendarProps(component: DateTimePicker, zone: string) {
    return {
        min: component.minDate ?? undefined,
        max: component.maxDate ?? undefined,
        unavailable: component.disabledDates?.length ? component.disabledDates : undefined,
        weekStartsOn: component.firstDayOfWeek ?? undefined,
        closeOnSelect: component.closeOnDateSelection ?? true,
        timeZone: component.withoutTime || component.withoutTimezone ? undefined : zone,
    };
}

// The registry's `Input` box with its focus and invalid rings, so that it lines up with the text inputs and selects of its
// row.
export const INPUT =
    'h-control w-full min-w-0 rounded-lg border border-input bg-transparent px-2.5 py-1 text-sm transition-(--control-transition) duration-(--duration-fast) outline-none placeholder:text-muted-foreground pointer-coarse:text-base hover:border-border-strong focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:border-border data-disabled:text-muted-foreground';

// Each segment takes the focus in turn, so the box draws the input's ring while one of them has it. A segment is an
// input, as wide as its `size` unless it sizes to its text: from a 24 px target that holds two tabular digits, the day
// period, such as PM or CH, takes what it needs.
export const TIME_BOX = cn(
    INPUT,
    'inline-flex w-fit shrink-0 items-center tabular-nums focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
    '[&_[data-slot=time-input-segment]]:min-h-6 [&_[data-slot=time-input-segment]:not([data-type=literal])]:field-sizing-content [&_[data-slot=time-input-segment]:not([data-type=literal])]:min-w-6 [&_[data-slot=time-input-segment]]:rounded-sm [&_[data-slot=time-input-segment]]:px-0.5 [&_[data-slot=time-input-segment]]:text-center [&_[data-slot=time-input-segment]]:outline-none [&_[data-slot=time-input-segment]:focus]:bg-accent [&_[data-slot=time-input-segment]:focus]:text-accent-foreground [&_[data-slot=time-input-segment][data-empty]]:text-muted-foreground',
);

/** The box around a date's input and its trigger: as wide as its container lets it, up to the field's `inputWidth`. */
export const DATE_BOX = 'relative w-full max-w-(--input-width)';

/** The custom property that `DATE_BOX` reads, from the schema's width of the date's input. */
export function inputWidth(component: DateTimePicker) {
    return { '--input-width': component.inputWidth } as CSSProperties;
}

/** A prefix or suffix icon inside the date's input, as an input group's add-on draws it. */
const AFFIX = 'pointer-events-none absolute top-1/2 size-4 -translate-y-1/2 text-muted-foreground';

/** The calendar's popup, as the registry's popover draws it, or a sheet on a small touch screen. */
export const POPUP =
    'rounded-xl border border-border bg-popover text-sm text-popover-foreground shadow-md outline-hidden data-[presentation=sheet]:rounded-b-none';

type TimeControlProps = {
    component: TimePicker | DateTimePicker;
    label: string;
    id?: string;
    value: string | null;
    onChange: (time: string | null) => void;
    onBlur?: () => void;
    describedBy?: string;
    invalid: boolean;
    disabled: boolean;
};

/**
 * A time of day on the formatting locale's clock: segments that the keyboard types and steps, or with an hours or
 * minutes step, a list of the times the steps allow, which shows a stored time off them too until it changes. A seconds
 * step keeps the segments, and the server checks it.
 */
export function TimeControl(props: TimeControlProps) {
    const { component, label, id, value, onChange, onBlur, describedBy, invalid, disabled } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const name = id ? undefined : t('forms.fields.date.time', { label });
    const readOnly = component.readOnly ?? undefined;
    const hoursStep = 'hoursStep' in component ? component.hoursStep : null;
    const { minutesStep, withoutSeconds } = component;
    const bounds = 'minTime' in component ? { min: component.minTime, max: component.maxTime } : {};
    const secondsStep = 'secondsStep' in component ? component.secondsStep : null;

    if ((hoursStep || minutesStep) && !secondsStep) {
        const times = steppedTimes(hoursStep ?? 1, minutesStep ?? 1, bounds.min, bounds.max);
        const current = value === null ? null : seconds(value);
        const clock = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit', timeZone: 'UTC' });
        const items = (current === null || times.includes(current) ? times : [current, ...times].sort()).map(
            (time) => ({ value: time, label: clock.format(Date.parse(`1970-01-01T${time}Z`)) }),
        );
        return (
            <Select
                virtualFocus
                items={items}
                value={current}
                onValueChange={(time) => onChange(time)}
                required={component.required}
                disabled={disabled}
                readOnly={readOnly}
            >
                <SelectTrigger
                    id={id}
                    aria-label={name}
                    onBlur={onBlur}
                    aria-invalid={invalid}
                    aria-describedby={describedBy}
                    // A definite width, which a range's end counts when it sizes its row, unlike a percentage.
                    className={cn(
                        'w-field-time max-w-full tabular-nums data-[size=default]:h-control dark:hover:bg-transparent',
                        controlState({ readOnly, disabled }),
                    )}
                >
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value} className="tabular-nums">
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        );
    }

    return (
        <TimeInput
            locale={locale}
            id={id}
            aria-label={id ? label : name}
            value={value === null ? null : value.slice(0, withoutSeconds ? 5 : 8)}
            onValueChange={(time) => onChange(time)}
            granularity={withoutSeconds ? 'minute' : 'second'}
            min={bounds.min?.slice(0, withoutSeconds ? 5 : 8)}
            max={bounds.max?.slice(0, withoutSeconds ? 5 : 8)}
            required={component.required}
            disabled={disabled}
            readOnly={readOnly}
            onBlur={onBlur}
            aria-invalid={invalid}
            aria-describedby={describedBy}
            className={cn(TIME_BOX, controlState({ readOnly }))}
        />
    );
}

/** The times, `HH:MM:00`, whose hour and minute are multiples of their steps, within `min` and `max`. */
function steppedTimes(hoursStep: number, minutesStep: number, min?: string | null, max?: string | null) {
    const times: string[] = [];
    for (let hour = 0; hour < 24; hour += hoursStep) {
        for (let minute = 0; minute < 60; minute += minutesStep) {
            const time = `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}:00`;
            if ((!min || time >= min) && (!max || time <= max)) times.push(time);
        }
    }
    return times;
}

/** The zone's offset beside the picker, such as `GMT+7`, named by the zone in its title. */
export function ZoneNote({ id, offset }: { id: string; offset: { name: string; offset: string } }) {
    return (
        <span id={id} title={offset.name} className="shrink-0 text-sm whitespace-nowrap text-muted-foreground">
            {offset.offset}
        </span>
    );
}

/** The browser's own date, date and time, or wall time input. */
function NativeDateTimePicker(props: FieldProps<DateTimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, withoutTime, minDate, maxDate, readOnly, prefixIcon, suffixIcon } = component;
    const zoneless = !!(withoutTime || component.withoutTimezone);
    const zone = usePickerZone(component);
    const length = component.withoutSeconds ? 16 : 19;
    const wire = typeof value === 'string' ? value : '';
    const show = (text: string) =>
        withoutTime ? date(text) : zoneless ? wallTimeText(text, length) : local(text, zone, length);
    const bound = (day: string, time: string) => (withoutTime ? day : `${day}T${time}`.slice(0, length));
    const [input, setInput] = useState(() => show(wire));
    const [shown, setShown] = useState(wire);
    const offset = zoneless ? null : timeZone(input, zone, useFormattingLocale());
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
    };
    const box = cn(
        'h-control',
        controlState({ readOnly, disabled }),
        withoutTime ? 'max-w-(--input-width)' : 'max-w-field-date-time',
    );

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div className="flex flex-wrap items-center gap-2" style={withoutTime ? inputWidth(component) : undefined}>
                {prefixIcon || suffixIcon ? (
                    <InputGroup aria-disabled={disabled || undefined} className={box}>
                        <InputGroupInput
                            {...control}
                            className={cn('dark:scheme-dark', groupControlState({ disabled }))}
                        />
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
                    <Input {...control} className={cn('dark:scheme-dark', box)} />
                )}
                {offset && <ZoneNote id={zoneId!} offset={offset} />}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/**
 * The wire value of what the input shows: a date or a wall time itself when `zoneless`, or else the wall time in `zone`
 * as an instant in UTC.
 */
function toWire(input: string, zoneless: boolean, zone: string) {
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
    return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/.test(value) ? value.slice(0, length).padEnd(length, ':00') : '';
}

/** `2026-12-02T17:00:00` for an instant that is 17:00 in `zone`, cut to `length` characters, or `''` for no instant. */
function local(value: string, zone: string, length: number) {
    const at = Date.parse(value);
    return value === '' || Number.isNaN(at) ? '' : wallTime(at, zone).slice(0, length);
}

/** The wall time in `zone` of the instant `at`, as `YYYY-MM-DDTHH:mm:ss`. */
function wallTime(at: number, zone: string) {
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
function zoneOffset(at: number, zone: string) {
    const second = Math.floor(at / 1000) * 1000;
    return Date.parse(`${wallTime(second, zone)}Z`) - second;
}

/**
 * The instant whose wall time in `zone` is `wall`, such as `2026-12-02T17:00`. The offset is taken again at the
 * instant first found, so that a wall time across a daylight saving change lands on the zone's offset there.
 */
function instant(wall: string, zone: string) {
    const asUtc = Date.parse(`${wall}Z`);
    if (Number.isNaN(asUtc)) return Number.NaN;
    return asUtc - zoneOffset(asUtc - zoneOffset(asUtc, zone), zone);
}

/**
 * The time zone `zone`, such as `Asia/Ho_Chi_Minh`, and its offset at the wall time `input` in it, or now, as `locale`
 * writes it, such as `GMT+7`.
 */
function timeZone(input: string, zone: string, locale: string) {
    const parsed = input === '' ? Number.NaN : instant(input, zone);
    const format = new Intl.DateTimeFormat(locale, { timeZone: zone, timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(parsed) ? Date.now() : parsed);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    return { name: zone, offset: offset ?? zone };
}
