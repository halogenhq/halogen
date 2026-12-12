import { errorId, type DateRangePicker, type DateTimePicker, type FieldProps } from '@halogenhq/core';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerInput,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { CalendarIcon } from 'lucide-react';
import { useMemo, useRef, useState } from 'react';
import {
    calendarProps,
    DATE_BOX,
    INPUT,
    inputWidth,
    POPUP,
    TimeControl,
    usePickerParts,
    usePickerZone,
    ZoneNote,
    zoneNote,
    type Parts,
} from '@/components/fields/date-time-picker';
import { FieldHeading } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/** One end of a range: the picker of its column, with the props that write the column. */
export type RangeEnd = FieldProps<DateTimePicker>;

/**
 * A range from a start to an end, which one calendar picks: its first day, then its last. Each end has an input of its
 * own, labelled by its column and as wide as its `inputWidth` at most, with the button that opens the calendar inside it
 * and a time beside it unless the range picks dates only, and writes its column as a date and time picker does. The
 * calendar opens under the range's row, from either end's button. The range is whole or empty: the calendar sets both
 * ends, and clearing either date clears both. A date typed at one end alone writes nothing, so once the input is left
 * the other end says that it is empty. The ends wrap where the column is narrow, and the zone's offset follows the end's
 * time on its row.
 */
export function DateRangePickerField({
    component,
    start,
    end,
}: {
    component: DateRangePicker;
    start: RangeEnd;
    end: RangeEnd;
}) {
    const t = useTranslator();
    const controller = useMemo(() => createDatePickerController(), []);
    const [row, setRow] = useState<HTMLElement | null>(null);
    const zone = usePickerZone(start.component);
    const [startParts, changeStart] = usePickerParts(start.component, start.value, start.onChange, zone);
    const [endParts, changeEnd] = usePickerParts(end.component, end.value, end.onChange, zone);
    const locale = useFormattingLocale();
    const offset = zoneNote(start.component, startParts, zone, locale);
    const zoneId = offset ? `${start.id}-time-zone` : undefined;
    const helperId = component.helperText ? `${start.id}-range-description` : undefined;
    const legendId = `${start.id}-range`;
    const range = startParts.date !== null && endParts.date !== null ? [startParts.date, endParts.date] : null;
    // Which ends hold text, read when an input is left or committed with Enter, for the values the range showed then:
    // a range that the form resets shows its own ends again.
    const inputs = useRef<Record<'start' | 'end', HTMLInputElement | null>>({ start: null, end: null });
    const shown = `${start.value}|${end.value}`;
    const [typed, setTyped] = useState({ shown, start: false, end: false });
    const lone = typed.shown === shown && range === null && typed.start !== typed.end;
    const note = () => setTyped({ shown, start: !!inputs.current.start?.value, end: !!inputs.current.end?.value });
    const focused = start.component.defaultFocusedDate;
    const ends = [
        { field: start, parts: startParts, change: changeStart, isEnd: false },
        { field: end, parts: endParts, change: changeEnd, isEnd: true },
    ];

    return (
        <FieldSet
            aria-labelledby={legendId}
            data-halogen-field="DateRangePicker"
            data-halogen-state={start.error || end.error ? 'invalid' : 'valid'}
            data-invalid={!!(start.error || end.error)}
            className="gap-2"
        >
            <FieldLegend id={legendId} variant="label">
                {component.label}
            </FieldLegend>
            <DatePicker
                locale={locale}
                mode="range"
                value={range as [string, string] | null}
                onValueChange={(next) => {
                    const [from, to] = Array.isArray(next) ? next : [null, null];
                    changeStart({ ...startParts, date: from });
                    changeEnd({ ...endParts, date: to });
                }}
                {...calendarProps(start.component, zone)}
                defaultMonth={(startParts.date ?? focused)?.slice(0, 7)}
                disabled={start.disabled && end.disabled}
                readOnly={start.component.readOnly ?? undefined}
                controller={controller}
            >
                <div ref={setRow} className="flex flex-wrap items-start gap-x-3 gap-y-2">
                    {ends.map(({ field, parts, change, isEnd }) => {
                        // The start's button is the range's own trigger, named by the range; the end's by its column.
                        const chooseLabel = t('forms.fields.date.choose', {
                            label: isEnd ? field.component.label : component.label,
                        });
                        const empty = lone && (isEnd ? typed.start : typed.end);
                        const error =
                            field.error ??
                            (empty ? t('forms.fields.date.range_incomplete', { label: field.component.label }) : null);
                        const describedBy =
                            [zoneId, helperId, field.ariaDescribedBy, empty && !field.error && errorId(field.id)]
                                .filter(Boolean)
                                .join(' ') || undefined;
                        return (
                            <div
                                key={field.id}
                                data-halogen-field="DateTimePicker"
                                data-halogen-state={error ? 'invalid' : 'valid'}
                                className="flex min-w-0 flex-col gap-1.5"
                            >
                                <FieldHeading component={field.component} id={field.id} />
                                <div className="flex flex-wrap items-center gap-2">
                                    <div className={DATE_BOX} style={inputWidth(field.component)}>
                                        <DatePickerInput
                                            end={isEnd}
                                            ref={(input) => {
                                                inputs.current[isEnd ? 'end' : 'start'] = input;
                                            }}
                                            id={field.id}
                                            required={field.component.required}
                                            onBlur={() => {
                                                note();
                                                field.onBlur?.();
                                            }}
                                            onKeyDown={(event) => event.key === 'Enter' && note()}
                                            aria-invalid={!!error}
                                            aria-describedby={describedBy}
                                            className={cn(INPUT, 'pe-9')}
                                        />
                                        {isEnd ? (
                                            // The picker's trigger is one part, the start's; the end's opens it too.
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="icon-xs"
                                                aria-haspopup="dialog"
                                                aria-label={chooseLabel}
                                                disabled={field.disabled}
                                                onClick={() => controller.toggle()}
                                                className={TRIGGER}
                                            >
                                                <CalendarIcon aria-hidden="true" />
                                            </Button>
                                        ) : (
                                            <DatePickerTrigger
                                                aria-label={chooseLabel}
                                                render={<Button variant="ghost" size="icon-xs" className={TRIGGER} />}
                                            >
                                                <CalendarIcon aria-hidden="true" />
                                            </DatePickerTrigger>
                                        )}
                                    </div>
                                    {!field.component.withoutTime && (
                                        <TimeControl
                                            component={field.component}
                                            label={field.component.label}
                                            value={parts.time}
                                            onChange={(time) => change({ ...parts, time } satisfies Parts)}
                                            onBlur={field.onBlur}
                                            describedBy={describedBy}
                                            invalid={!!error}
                                            disabled={field.disabled}
                                        />
                                    )}
                                    {isEnd && offset && <ZoneNote id={zoneId!} offset={offset} />}
                                </div>
                                <FieldError id={errorId(field.id)}>{error}</FieldError>
                            </div>
                        );
                    })}
                </div>
                <DatePickerContent anchor={row} className={POPUP}>
                    <CalendarMonths />
                </DatePickerContent>
            </DatePicker>
            {component.helperText && <FieldDescription id={helperId}>{component.helperText}</FieldDescription>}
        </FieldSet>
    );
}

/** A date's calendar button, inside the end of its input. */
const TRIGGER = 'absolute end-1.5 top-1/2 -translate-y-1/2 text-muted-foreground';
