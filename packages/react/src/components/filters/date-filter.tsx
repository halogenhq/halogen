import {
    DATE_RANGES,
    RANGE_LABELS,
    dateRange,
    joinEnd,
    namedRange,
    splitEnd,
    toDateRange,
} from '@halogenhq/core/date-filter';
import type { FilterOf } from '@halogenhq/core/filters';
import { firstDayOfWeek, todayDate } from '@ui-sdk/core/date';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { CalendarIcon, CheckIcon } from 'lucide-react';
import { useId, useMemo, useState } from 'react';
import { DateInput, POPUP } from '@/components/fields/date-time-picker';
import { TimeBox } from '@/components/fields/time-box';
import type { FilterProps } from '@/components/filters/filter-select';
import { Button } from '@/components/patterns/button';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { Field, FieldLabel } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The calendar picks both ends, so a range that the query string leaves open at one shows in the filter's chip alone.
export function DateFilter({ filter, value, onChange, labelId }: FilterProps<FilterOf<'DateFilter'>>) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const controller = useMemo(() => createDatePickerController(), []);
    const [row, setRow] = useState<HTMLElement | null>(null);
    const id = useId();
    const today = todayDate(timeZone);
    const [from, until] = dateRange(value, today, firstDayOfWeek(locale)).map(splitEnd);
    const range = from.date && until.date ? ([from.date, until.date] as [string, string]) : null;
    const named = namedRange(value);
    const hasTime = filter.time === true;
    const ends = [
        { end: from, isEnd: false, label: t('table.filters.date.from'), timeLabel: t('table.filters.date.from_time') },
        {
            end: until,
            isEnd: true,
            label: t('table.filters.date.until'),
            timeLabel: t('table.filters.date.until_time'),
        },
    ];
    const changeTime = (isEnd: boolean, time: string | null) => {
        const [start, last] = [
            joinEnd(from.date, isEnd ? from.time : time),
            joinEnd(until.date, isEnd ? time : until.time),
        ];
        onChange(toDateRange(start, last));
    };

    return (
        <DatePicker
            locale={locale}
            mode="range"
            value={range}
            onValueChange={(next) => {
                const [start, last] = Array.isArray(next) ? next : [null, null];
                onChange(toDateRange(joinEnd(start, from.time), joinEnd(last, until.time)));
            }}
            today={today}
            controller={controller}
        >
            <div className="@container/date-filter">
                <div
                    ref={setRow}
                    role="group"
                    aria-labelledby={labelId}
                    className={cn(
                        'flex flex-col gap-2',
                        hasTime ? '@lg/date-filter:flex-row' : '@xs/date-filter:flex-row',
                    )}
                >
                    {ends.map(({ end, isEnd, label, timeLabel }) => {
                        const choose = t('forms.fields.date.choose', { label });
                        // Each end is named by a label of its own, as a form's From and To are, not by its placeholder.
                        return (
                            <Field key={label} className="min-w-0 flex-1">
                                <FieldLabel htmlFor={`${id}-${isEnd ? 'until' : 'from'}`}>{label}</FieldLabel>
                                <div className="flex min-w-0 gap-2">
                                    <InputGroup className="flex-1">
                                        <DateInput end={isEnd} id={`${id}-${isEnd ? 'until' : 'from'}`} />
                                        <InputGroupAddon align="inline-end">
                                            {isEnd ? (
                                                // The picker's trigger is one part, the start's; the end's opens it too.
                                                <InputGroupButton
                                                    size="icon-xs"
                                                    aria-haspopup="dialog"
                                                    aria-label={choose}
                                                    onClick={() => controller.toggle()}
                                                >
                                                    <CalendarIcon aria-hidden="true" />
                                                </InputGroupButton>
                                            ) : (
                                                <DatePickerTrigger
                                                    aria-label={choose}
                                                    render={<InputGroupButton size="icon-xs" variant="ghost" />}
                                                >
                                                    <CalendarIcon aria-hidden="true" />
                                                </DatePickerTrigger>
                                            )}
                                        </InputGroupAddon>
                                    </InputGroup>
                                    {hasTime && (
                                        <TimeBox
                                            locale={locale}
                                            aria-label={timeLabel}
                                            granularity="minute"
                                            value={end.time}
                                            disabled={!end.date}
                                            onValueChange={(time) => changeTime(isEnd, time)}
                                        />
                                    )}
                                </div>
                            </Field>
                        );
                    })}
                </div>
            </div>
            <DatePickerContent
                anchor={row}
                className={cn(POPUP, 'flex max-h-(--available-height) flex-col gap-2 overflow-y-auto p-2 sm:flex-row')}
            >
                <div
                    role="group"
                    aria-label={t('table.filters.date.presets')}
                    className="flex flex-wrap gap-1 sm:grid sm:w-72 sm:grid-flow-col sm:grid-cols-2 sm:grid-rows-8 sm:border-e sm:pe-2"
                >
                    {DATE_RANGES.map((range) => (
                        <Button
                            key={range}
                            variant="ghost"
                            size="sm"
                            aria-pressed={range === named}
                            className="group/range justify-between aria-pressed:font-medium"
                            onClick={() => {
                                onChange(range);
                                controller.close();
                            }}
                        >
                            {t(RANGE_LABELS[range])}
                            <CheckIcon aria-hidden="true" className="invisible group-aria-pressed/range:visible" />
                        </Button>
                    ))}
                </div>
                <CalendarMonths />
            </DatePickerContent>
        </DatePicker>
    );
}
