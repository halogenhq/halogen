import {
    CalendarGrid,
    CalendarHeading,
    CalendarMonthSelect,
    CalendarNext,
    CalendarPrevious,
    CalendarWeekday,
    CalendarWeekdays,
    CalendarWeeks,
    CalendarYearSelect,
} from '@ui-sdk/react/calendar';
import { ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import type { CSSProperties } from 'react';
import { buttonVariants } from '@/components/ui/button';
import { CalendarDay } from '@/components/ui/calendar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A date picker's calendar: its month and year, each a choice of its own, with Previous and Next around them, worded in
// the panel's language, and the registry's days, each a small control that grows to the coarse pointer's hit size. It
// sits in a date picker's popup, whose root holds the calendar's state.
export function CalendarMonths({ className }: { className?: string }) {
    const t = useTranslator();
    const arrow = cn(
        buttonVariants({ variant: 'ghost' }),
        'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50 rtl:[&_svg]:rotate-180',
    );
    return (
        <div
            data-slot="calendar"
            className={cn('relative w-fit p-2', className)}
            style={{ '--cell-size': 'calc(var(--spacing) * 7)', '--cell-radius': 'var(--radius-md)' } as CSSProperties}
        >
            <div className="absolute inset-x-2 top-2 flex items-center justify-between gap-1">
                <CalendarPrevious aria-label={t('forms.fields.date.previous_month')} className={arrow}>
                    <ChevronLeftIcon className="size-4 rtl:rotate-180" aria-hidden="true" />
                </CalendarPrevious>
                <CalendarNext aria-label={t('forms.fields.date.next_month')} className={arrow}>
                    <ChevronRightIcon className="size-4 rtl:rotate-180" aria-hidden="true" />
                </CalendarNext>
            </div>
            <CalendarGrid className="w-full border-collapse">
                <caption className="mb-4">
                    <div className="flex h-(--cell-size) w-full items-center justify-center px-(--cell-size)">
                        {/* Announces the month as it changes. */}
                        <CalendarHeading className="sr-only" />
                        <Choice of={CalendarMonthSelect} label={t('forms.fields.date.month')} />
                        <Choice of={CalendarYearSelect} label={t('forms.fields.date.year')} />
                    </div>
                </caption>
                <CalendarWeekdays className="[&>tr]:flex">
                    {(index) => (
                        <CalendarWeekday
                            index={index}
                            className="flex-1 rounded-(--cell-radius) text-xs font-normal text-muted-foreground select-none"
                        >
                            {(state) => state.label.slice(0, 2)}
                        </CalendarWeekday>
                    )}
                </CalendarWeekdays>
                <CalendarWeeks className="[&>tr]:mt-2 [&>tr]:flex [&>tr]:w-full [&>tr>td]:flex-1">
                    {(cell) => <CalendarDay value={cell.date} />}
                </CalendarWeeks>
            </CalendarGrid>
        </div>
    );
}

// The browser's own list, under the text of what it holds.
function Choice({ of: Select, label }: { of: typeof CalendarMonthSelect; label: string }) {
    return (
        <Select
            aria-label={label}
            className="absolute inset-0 cursor-pointer appearance-none bg-popover opacity-0"
            render={(props, state) => (
                <span className="relative rounded-(--cell-radius) border border-transparent hover:bg-accent has-focus-visible:border-ring has-focus-visible:ring-3 has-focus-visible:ring-ring/50">
                    <span
                        aria-hidden="true"
                        className="flex h-[calc(var(--cell-size)-2px)] items-center ps-0.5 text-sm font-medium select-none"
                    >
                        {state.options.find((option) => option.value === state.value)?.label ?? state.value}
                        <ChevronDownIcon className="size-3 text-muted-foreground" />
                    </span>
                    <select {...props} />
                </span>
            )}
        />
    );
}
