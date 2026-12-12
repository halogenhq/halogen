import {
    CalendarGrid,
    CalendarHeading,
    CalendarNext,
    CalendarPrevious,
    CalendarWeekday,
    CalendarWeekdays,
    CalendarWeeks,
} from '@ui-sdk/react/calendar';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import type { CSSProperties } from 'react';
import { buttonVariants } from '@/components/ui/button';
import { CalendarDay } from '@/components/ui/calendar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * A date picker's calendar: its month with Previous and Next around the heading, worded in the panel's language, and
 * the registry's days, each a small control that grows to the coarse pointer's hit size. It sits in a date picker's
 * popup, whose root holds the calendar's state.
 */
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
            style={{ '--cell-size': 'var(--control-h-sm)', '--cell-radius': 'var(--radius-md)' } as CSSProperties}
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
                        <CalendarHeading className="text-sm font-medium select-none" />
                    </div>
                </caption>
                <CalendarWeekdays className="[&>tr]:flex">
                    {(index) => (
                        <CalendarWeekday
                            index={index}
                            className="flex-1 rounded-(--cell-radius) text-small font-normal text-muted-foreground select-none"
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
