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
    DatePicker,
    DatePickerContent,
    DatePickerHint,
    DatePickerInput,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { CalendarIcon } from 'lucide-react';
import { use, useState, type ChangeEvent, type ComponentProps, type CSSProperties } from 'react';
import { Tip } from '@/components/patterns/tip';
import { FieldHeading, FieldHelperText, InsideLabel, useLabelInside } from '@/components/fields/field-label';
import { TimeBox } from '@/components/fields/time-box';
import { ZoneContext } from '@/components/fields/zone-context';
import { Icon } from '@/components/icon';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { Field, FieldError, FieldTitle } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The store keeps the record's own value until the user changes it, so saving another field keeps its precision.
export function DateTimePickerField(props: FieldProps<DateTimePicker>) {
    return props.component.native ? <NativeDateTimePicker {...props} /> : <DesignedDateTimePicker {...props} />;
}

function DesignedDateTimePicker(props: FieldProps<DateTimePicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const zone = usePickerZone(component);
    const [parts, change] = usePickerParts(component, value, onChange, zone);
    const { offset, zoneId } = useZoneNote(component, parts, zone, id);
    const labelInside = useLabelInside(component);
    const describedBy = [zoneId, ariaDescribedBy].filter(Boolean).join(' ') || undefined;

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            {!labelInside && <FieldHeading component={component} id={id} />}
            {/* The date, the time and the zone sit in a row that wraps in a narrow column, such as an aside's. */}
            <div data-slot="date-time" className="flex flex-wrap items-center gap-2">
                <CalendarPicker
                    component={component}
                    id={id}
                    label={component.label}
                    labelInside={labelInside}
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

export function usePickerZone(component: DateTimePicker) {
    const panelZone = useTimeZone();
    return component.timezone ?? panelZone;
}

// A date picked without a time takes midnight, and a time picked without a date waits for one, unwritten.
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
    labelInside: boolean;
    value: string | null;
    onChange: (date: string | null) => void;
    onBlur?: () => void;
    describedBy?: string;
    invalid: boolean;
    disabled: boolean;
    zone: string;
};

function CalendarPicker(props: CalendarPickerProps) {
    const { component, id, label, labelInside, value, onChange, onBlur, describedBy, invalid, disabled, zone } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const { prefixIcon, suffixIcon } = component;

    return (
        <DatePicker
            locale={locale}
            value={value}
            onValueChange={(next) => onChange(typeof next === 'string' ? next : null)}
            {...calendarProps(component, zone)}
            defaultMonth={value?.slice(0, 7)}
            disabled={disabled}
            readOnly={component.readOnly ?? undefined}
        >
            <InputGroup className={INPUT_WIDTH} style={inputWidth(component)}>
                {labelInside && <InsideLabel label={label} id={id} />}
                <DateInput
                    id={id}
                    required={component.required}
                    onBlur={onBlur}
                    aria-invalid={invalid}
                    aria-describedby={describedBy}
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

// Shows the locale's format while it is empty, and describes the input with it.
export function DateInput({ 'aria-describedby': describedBy, ...props }: ComponentProps<typeof DatePickerInput>) {
    return (
        <DatePickerHint
            render={(hint, { placeholder }) => (
                <>
                    <span {...hint} className="sr-only">
                        {placeholder}
                    </span>
                    <DatePickerInput
                        {...props}
                        placeholder={placeholder}
                        // The picker describes its input with the hint alone.
                        render={(input) => (
                            <InputGroupInput
                                {...input}
                                aria-describedby={[describedBy, hint.id].filter(Boolean).join(' ')}
                            />
                        )}
                    />
                </>
            )}
        />
    );
}

export function calendarProps(component: DateTimePicker, zone: string) {
    return {
        min: component.minDate ?? undefined,
        max: component.maxDate ?? undefined,
        unavailable: component.disabledDates?.length ? component.disabledDates : undefined,
        weekStartsOn: component.firstDayOfWeek ?? undefined,
        closeOnSelect: true,
        timeZone: component.withoutTime || component.withoutTimezone ? undefined : zone,
    };
}

// The date's input is as wide as its container lets it, up to the field's `inputWidth`, which fits a date at 14 px. On a
// coarse pointer the text is 16 px.
export const INPUT_WIDTH = 'max-w-(--input-width) pointer-coarse:max-w-[calc(var(--input-width)*16/14)]';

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

export function TimeControl(props: TimeControlProps) {
    const { component, label, id, value, onChange, onBlur, describedBy, invalid, disabled } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const name = id ? undefined : t('forms.fields.date.time', { label });
    const readOnly = component.readOnly ?? undefined;
    const { minutesStep, withoutSeconds } = component;
    const bounds = 'minTime' in component ? { min: component.minTime, max: component.maxTime } : {};

    if (minutesStep) {
        const times = steppedTimes(minutesStep, bounds.min, bounds.max);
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
                    className="w-28! max-w-full tabular-nums"
                >
                    <SelectValue placeholder={t('forms.fields.date.time_placeholder')} />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        {items.map((item) => (
                            <SelectItem key={item.value} value={item.value} className="tabular-nums">
                                {item.label}
                            </SelectItem>
                        ))}
                    </SelectGroup>
                </SelectContent>
            </Select>
        );
    }

    return (
        <TimeBox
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
        />
    );
}

// The zone beside an input, unless the input's grid says it once for several.
export function useZoneNote(component: DateTimePicker, parts: Parts, zone: string, id: string) {
    const shared = use(ZoneContext);
    const offset = zoneNote(component, parts, zone, useFormattingLocale());
    if (!offset) return { offset };
    if (shared && shared.timezone === (component.timezone ?? null)) return { offset: null, zoneId: shared.id };
    return { offset, zoneId: `${id}-time-zone` };
}

// The zone of `inputs`. Where their dates have different offsets in it, as across a clock change, each names its own.
export function SharedZoneField({ id, inputs, values }: { id: string; inputs: DateTimePicker[]; values: unknown[] }) {
    const t = useTranslator();
    const zone = usePickerZone(inputs[0]);
    const locale = useFormattingLocale();
    const offsets = inputs.map((input, index) => {
        const wire = typeof values[index] === 'string' ? values[index] : '';
        return zoneNote(input, partsOf(wire, input, zone), zone, locale)?.offset ?? zone;
    });
    const lines =
        new Set(offsets).size === 1
            ? offsets.slice(0, 1)
            : offsets.map((offset, index) => `${inputs[index].label}: ${offset}`);
    return (
        <div data-halogen-time-zone="" className="flex flex-col gap-2">
            <FieldTitle className="min-h-5">{t('forms.fields.date.time_zone')}</FieldTitle>
            <Tip
                type="label"
                text={zone}
                render={<span id={id} />}
                className="flex min-h-8 flex-col justify-center text-sm text-muted-foreground tabular-nums"
            >
                {lines.map((line) => (
                    <span key={line}>{line}</span>
                ))}
            </Tip>
        </div>
    );
}

export function ZoneNote({ id, offset }: { id: string; offset: { name: string; offset: string } }) {
    return (
        <Tip
            type="label"
            text={offset.name}
            render={<span id={id} />}
            className="shrink-0 text-sm whitespace-nowrap text-muted-foreground"
        >
            {offset.offset}
        </Tip>
    );
}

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
    const { offset, zoneId } = useZoneNote(
        component,
        { date: input.slice(0, 10) || null, time: input.slice(11) || null },
        zone,
        id,
    );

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
    const box = withoutTime ? INPUT_WIDTH : 'max-w-96';

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            <FieldHeading component={component} id={id} />
            <div className="flex flex-wrap items-center gap-2" style={withoutTime ? inputWidth(component) : undefined}>
                {prefixIcon || suffixIcon ? (
                    <InputGroup aria-disabled={disabled || undefined} className={box}>
                        <InputGroupInput {...control} className="dark:scheme-dark" />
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
