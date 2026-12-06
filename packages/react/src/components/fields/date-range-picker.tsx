import { errorId, type DateRangePicker, type DateTimePicker, type FieldProps } from '@halogenhq/core';
import { DatePicker, DatePickerContent, DatePickerInput, DatePickerTrigger } from '@ui-sdk/react/date-picker';
import { cn } from 'cn';
import { CalendarIcon } from 'lucide-react';
import {
    calendarProps,
    INPUT,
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
import { CalendarMonths } from '@/components/ui/calendar';
import { FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

/** One end of a range: the picker of its column, with the props that write the column. */
export type RangeEnd = FieldProps<DateTimePicker>;

/**
 * A range from a start to an end, which one calendar picks: its first day, then its last. Each end has an input of its
 * own, labelled by its column, with a time beside it unless the range picks dates only, and writes its column as a
 * date and time picker does. The range is whole or empty: the calendar sets both ends, and clearing either date clears
 * both. The zone's offset follows the inputs, under them on a small screen.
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
    const zone = usePickerZone(start.component);
    const [startParts, changeStart] = usePickerParts(start.component, start.value, start.onChange, zone);
    const [endParts, changeEnd] = usePickerParts(end.component, end.value, end.onChange, zone);
    const offset = zoneNote(start.component, startParts, zone);
    const zoneId = offset ? `${start.id}-time-zone` : undefined;
    const helperId = component.helperText ? `${start.id}-range-description` : undefined;
    const legendId = `${start.id}-range`;
    const range = startParts.date !== null && endParts.date !== null ? [startParts.date, endParts.date] : null;
    const focused = start.component.defaultFocusedDate;
    const ends = [
        { field: start, parts: startParts, change: changeStart, isEnd: false },
        { field: end, parts: endParts, change: changeEnd, isEnd: true },
    ];

    return (
        <FieldSet aria-labelledby={legendId} data-invalid={!!(start.error || end.error)} className="gap-2">
            <FieldLegend id={legendId} variant="label">
                {component.label}
            </FieldLegend>
            <DatePicker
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
            >
                <div className="flex flex-col gap-2 sm:flex-row sm:items-start">
                    <div className="grid flex-1 gap-3 sm:grid-cols-2">
                        {ends.map(({ field, parts, change, isEnd }) => {
                            const describedBy =
                                [zoneId, helperId, field.ariaDescribedBy].filter(Boolean).join(' ') || undefined;
                            return (
                                <div key={field.id} className="flex min-w-0 flex-col gap-1.5">
                                    <FieldHeading component={field.component} id={field.id} />
                                    <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                                        <div className="relative w-full sm:w-auto">
                                            <DatePickerInput
                                                end={isEnd}
                                                id={field.id}
                                                required={field.component.required}
                                                onBlur={field.onBlur}
                                                aria-invalid={!!field.error}
                                                aria-describedby={describedBy}
                                                className={cn(INPUT, !isEnd && 'pe-9', 'sm:w-40')}
                                            />
                                            {!isEnd && (
                                                <DatePickerTrigger
                                                    aria-label={t('forms.fields.date.choose', {
                                                        label: component.label,
                                                    })}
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
                                                invalid={!!field.error}
                                                disabled={field.disabled}
                                            />
                                        )}
                                    </div>
                                    <FieldError id={errorId(field.id)}>{field.error}</FieldError>
                                </div>
                            );
                        })}
                    </div>
                    {offset && (
                        <div className="sm:pt-8">
                            <ZoneNote id={zoneId!} offset={offset} />
                        </div>
                    )}
                </div>
                <DatePickerContent className={POPUP}>
                    <CalendarMonths
                        previousLabel={t('forms.fields.date.previous_month')}
                        nextLabel={t('forms.fields.date.next_month')}
                    />
                </DatePickerContent>
            </DatePicker>
            {component.helperText && <FieldDescription id={helperId}>{component.helperText}</FieldDescription>}
        </FieldSet>
    );
}
