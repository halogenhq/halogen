import * as CalendarPrimitive from '@ui-sdk/react/calendar';
import { cn } from 'cn';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import * as React from 'react';

import { buttonVariants } from '@/components/ui/button';

/**
 * A calendar's month, with Previous and Next around its heading, its weekdays and its days, as a date picker's popup
 * holds it. `previousLabel` and `nextLabel` name the arrows, which UI SDK names in English otherwise.
 */
function CalendarMonths({
    className,
    previousLabel,
    nextLabel,
}: {
    className?: string;
    previousLabel: string;
    nextLabel: string;
}) {
    const arrow = cn(
        buttonVariants({ variant: 'ghost' }),
        'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50 rtl:[&_svg]:rotate-180',
    );
    return (
        <div
            data-slot="calendar"
            className={cn(
                'relative w-fit p-2 [--cell-radius:var(--radius-md)] [--cell-size:--spacing(8)] pointer-coarse:[--cell-size:--spacing(11)]',
                className,
            )}
        >
            <div className="absolute inset-x-2 top-2 flex items-center justify-between gap-1">
                <CalendarPrimitive.CalendarPrevious aria-label={previousLabel} className={arrow}>
                    <ChevronLeftIcon className="size-4" aria-hidden="true" />
                </CalendarPrimitive.CalendarPrevious>
                <CalendarPrimitive.CalendarNext aria-label={nextLabel} className={arrow}>
                    <ChevronRightIcon className="size-4" aria-hidden="true" />
                </CalendarPrimitive.CalendarNext>
            </div>
            <CalendarPrimitive.CalendarGrid className="w-full border-collapse">
                <caption className="mb-4">
                    <div className="flex h-(--cell-size) w-full items-center justify-center px-(--cell-size)">
                        <CalendarPrimitive.CalendarHeading className="text-sm font-medium select-none" />
                    </div>
                </caption>
                <CalendarPrimitive.CalendarWeekdays className="[&>tr]:flex">
                    {(index) => (
                        <CalendarPrimitive.CalendarWeekday
                            index={index}
                            className="flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none"
                        >
                            {(state) => state.label.slice(0, 2)}
                        </CalendarPrimitive.CalendarWeekday>
                    )}
                </CalendarPrimitive.CalendarWeekdays>
                <CalendarPrimitive.CalendarWeeks className="[&>tr]:mt-2 [&>tr]:flex [&>tr]:w-full [&>tr>td]:flex-1">
                    {(cell) => <CalendarDay value={cell.date} />}
                </CalendarPrimitive.CalendarWeeks>
            </CalendarPrimitive.CalendarGrid>
        </div>
    );
}

function CalendarDay({ className, children, ...props }: React.ComponentProps<typeof CalendarPrimitive.CalendarDay>) {
    return (
        <CalendarPrimitive.CalendarDay
            className={cn(
                'group/day relative aspect-square h-full w-full rounded-(--cell-radius) p-0 text-center outline-none select-none',
                '[&:first-child[data-selected]>span]:rounded-s-(--cell-radius) [&:last-child[data-selected]>span]:rounded-e-(--cell-radius)',
                'data-today:rounded-(--cell-radius) data-today:bg-muted data-today:text-foreground data-today:data-[selected]:rounded-none',
                'data-range-start:isolate data-range-start:z-0 data-range-start:rounded-s-(--cell-radius) data-range-start:bg-muted data-range-start:after:absolute data-range-start:after:inset-y-0 data-range-start:after:end-0 data-range-start:after:w-4 data-range-start:after:bg-muted',
                'data-range-middle:rounded-none',
                'data-range-end:isolate data-range-end:z-0 data-range-end:rounded-e-(--cell-radius) data-range-end:bg-muted data-range-end:after:absolute data-range-end:after:inset-y-0 data-range-end:after:start-0 data-range-end:after:w-4 data-range-end:after:bg-muted',
                'data-outside:text-muted-foreground',
                'data-unavailable:line-through data-disabled:text-muted-foreground data-disabled:opacity-50',
                className,
            )}
            {...props}
        >
            {(state) => {
                const isRange = state.rangeStart || state.rangeEnd || state.inRange;
                const isMiddle = state.inRange && !state.rangeStart && !state.rangeEnd;

                return (
                    <span
                        data-selected-single={state.selected && !isRange}
                        data-range-start={state.rangeStart}
                        data-range-end={state.rangeEnd}
                        data-range-middle={isMiddle}
                        className={cn(
                            buttonVariants({ variant: 'ghost', size: 'icon' }),
                            'relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) flex-col gap-1 border-0 leading-none font-normal group-focus-visible/day:relative group-focus-visible/day:z-10 group-focus-visible/day:border-ring group-focus-visible/day:ring-[3px] group-focus-visible/day:ring-ring/50 data-[range-end=true]:rounded-(--cell-radius) data-[range-end=true]:rounded-e-(--cell-radius) data-[range-end=true]:bg-primary data-[range-end=true]:text-primary-foreground data-[range-middle=true]:rounded-none data-[range-middle=true]:bg-muted data-[range-middle=true]:text-foreground data-[range-start=true]:rounded-(--cell-radius) data-[range-start=true]:rounded-s-(--cell-radius) data-[range-start=true]:bg-primary data-[range-start=true]:text-primary-foreground data-[selected-single=true]:bg-primary data-[selected-single=true]:text-primary-foreground dark:hover:text-foreground [&>span]:text-xs [&>span]:opacity-70',
                        )}
                    >
                        {typeof children === 'function' ? children(state) : (children ?? state.label)}
                    </span>
                );
            }}
        </CalendarPrimitive.CalendarDay>
    );
}

export { CalendarDay, CalendarMonths };
