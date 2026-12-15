import { errorId, type DateTimePicker, type FieldProps, type TimePicker } from '@halogenhq/core';
import {
    MIDNIGHT,
    nativeText,
    partsOf,
    steppedTimes,
    toWire,
    wireOf,
    withSeconds,
    zoneNote,
    type Parts,
} from '@halogenhq/core/date-time';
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
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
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
            <InputGroup
                className={cn(
                    'h-control max-w-(--input-width)',
                    controlState({ readOnly: component.readOnly, disabled }),
                )}
                style={inputWidth(component)}
            >
                <DatePickerInput
                    id={id}
                    required={component.required}
                    onBlur={onBlur}
                    aria-invalid={invalid}
                    aria-describedby={describedBy}
                    render={<InputGroupInput className={groupControlState({ disabled })} />}
                />
                {prefixIcon && (
                    <InputGroupAddon align="inline-start">
                        <Icon name={prefixIcon} aria-hidden="true" />
                    </InputGroupAddon>
                )}
                <InputGroupAddon align="inline-end">
                    {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" />}
                    <DatePickerTrigger
                        aria-label={t('forms.fields.date.choose', { label })}
                        render={<InputGroupButton size="icon-xs" variant="ghost" />}
                    >
                        <CalendarIcon aria-hidden="true" />
                    </DatePickerTrigger>
                </InputGroupAddon>
            </InputGroup>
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
        closeOnSelect: !component.withoutClosingOnDateSelection,
        timeZone: component.withoutTime || component.withoutTimezone ? undefined : zone,
    };
}

// The date's input is as wide as its container lets it, up to the field's `inputWidth`.
export function inputWidth(component: DateTimePicker) {
    return { '--input-width': component.inputWidth } as CSSProperties;
}

// The calendar's popup, which a small touch screen shows as a sheet.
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

// A seconds step keeps the segments rather than list every second, and the server checks it.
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
        const current = value === null ? null : withSeconds(value);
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
                    // A definite width, which a range's end counts when it sizes its row, unlike a percentage. It is
                    // important over the registry's fit, which its merge keeps beside a name it doesn't know, and a
                    // field's full width for its children.
                    className={cn(
                        'w-field-time! max-w-full tabular-nums data-[size=default]:h-control dark:hover:bg-transparent',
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
            render={<InputGroup />}
            // Its minimum is important over the group's `min-w-0`, which the registry's merge keeps beside a name it
            // doesn't know.
            className={cn(
                'h-control w-fit min-w-field-time! shrink-0 time-segments',
                controlState({ readOnly, disabled }),
            )}
        />
    );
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
    const show = (text: string) => nativeText(text, component, zone, length);
    const bound = (day: string, time: string) => (withoutTime ? day : `${day}T${time}`.slice(0, length));
    const [input, setInput] = useState(() => show(wire));
    const [shown, setShown] = useState(wire);
    const offset = zoneNote(
        component,
        { date: input.slice(0, 10) || null, time: input.slice(11) || null },
        zone,
        useFormattingLocale(),
    );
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
