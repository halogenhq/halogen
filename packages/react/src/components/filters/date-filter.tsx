import { type MessageKey } from '@halogenhq/core';
import {
    DATE_PRESETS,
    dateRange,
    joinEnd,
    presetRange,
    splitEnd,
    toDateRange,
    todayIn,
    type DatePreset,
} from '@halogenhq/core/date-filter';
import type { FilterOf } from '@halogenhq/core/filters';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerInput,
    DatePickerPreset,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { TimeInput } from '@ui-sdk/react/time-input';
import { CalendarIcon } from 'lucide-react';
import { useMemo, useState } from 'react';
import { controlState } from '@/components/fields/control-state';
import { POPUP } from '@/components/fields/date-time-picker';
import type { FilterProps } from '@/components/filters/filter-select';
import { Button } from '@/components/ui/button';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/** The catalog's name of each preset. */
const PRESET_LABELS: Record<DatePreset, MessageKey> = {
    today: 'table.filters.date.today',
    yesterday: 'table.filters.date.yesterday',
    last_7_days: 'table.filters.date.last_7_days',
    last_30_days: 'table.filters.date.last_30_days',
    this_month: 'table.filters.date.this_month',
    last_month: 'table.filters.date.last_month',
    this_year: 'table.filters.date.this_year',
};

/**
 * A range of days on one calendar, with presets such as the last seven days computed from today in the panel's zone:
 * `filter[name]` is `from..until`, and absent while the range is empty. Each end shows its name until it holds a date,
 * and its own button opens the calendar under the range. A column with a time takes a time beside each end, which
 * narrows it to the minute. The ends stand side by side where the filter's cell has the room, and one above the other
 * where it hasn't, and the calendar opens in a sheet on a small touch screen. A range that the query string leaves open
 * at one end shows in the filter's chip, and the calendar picks both ends.
 */
export function DateFilter({ filter, value, onChange, labelId }: FilterProps<FilterOf<'DateFilter'>>) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const controller = useMemo(() => createDatePickerController(), []);
    const [row, setRow] = useState<HTMLElement | null>(null);
    const today = todayIn(timeZone);
    const [from, until] = dateRange(value).map(splitEnd);
    const range = from.date && until.date ? ([from.date, until.date] as [string, string]) : null;
    const hasTime = filter.hasTime === true;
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
                        hasTime
                            ? '@lg/date-filter:flex-row @lg/date-filter:items-center'
                            : '@2xs/date-filter:flex-row @2xs/date-filter:items-center',
                    )}
                >
                    {ends.map(({ end, isEnd, label, timeLabel }) => {
                        const choose = t('forms.fields.date.choose', { label: isEnd ? label : filter.label });
                        return (
                            <div key={label} className="flex min-w-0 flex-1 gap-2">
                                <InputGroup className={cn('h-control min-w-0 flex-1', controlState({}))}>
                                    <DatePickerInput
                                        end={isEnd}
                                        aria-label={label}
                                        placeholder={label}
                                        render={<InputGroupInput />}
                                    />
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
                                    <TimeInput
                                        locale={locale}
                                        aria-label={timeLabel}
                                        granularity="minute"
                                        value={end.time}
                                        disabled={!end.date}
                                        onValueChange={(time) => changeTime(isEnd, time)}
                                        render={<InputGroup />}
                                        className={cn(
                                            'h-control w-fit min-w-field-time! shrink-0 time-segments',
                                            controlState({ disabled: !end.date }),
                                        )}
                                    />
                                )}
                            </div>
                        );
                    })}
                </div>
            </div>
            <DatePickerContent anchor={row} className={cn(POPUP, 'flex flex-col gap-2 p-2 sm:flex-row')}>
                <div
                    role="group"
                    aria-label={t('table.filters.date.presets')}
                    className="flex flex-wrap gap-1 sm:w-36 sm:flex-col sm:flex-nowrap sm:border-e sm:pe-2"
                >
                    {DATE_PRESETS.map((preset) => (
                        <DatePickerPreset
                            key={preset}
                            value={presetRange(preset, today)}
                            render={
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    className="justify-start data-[selected]:bg-inset data-[selected]:font-medium"
                                />
                            }
                        >
                            {t(PRESET_LABELS[preset])}
                        </DatePickerPreset>
                    ))}
                </div>
                <CalendarMonths />
            </DatePickerContent>
        </DatePicker>
    );
}
