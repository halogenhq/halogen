import type { CalendarView } from '@halogenhq/core';
import { steppedDate } from '@halogenhq/core/calendar';
import type { ListParams } from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { use } from 'react';
import { Button } from '@/components/patterns/button';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { ListCardContext } from '@/components/table/list-frame';
import { ButtonGroup } from '@/components/ui/button-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props<View extends CalendarView> = {
    title: string;
    views: View[];
    view: View;
    date: string;
    onVisit: (changes: ListParams) => void;
    onView: (view: View) => void;
};

// The period that a calendar or a planner shows, the ones beside it and the views.
export function PeriodBar<View extends CalendarView>({ title, views, view, date, onVisit, onView }: Props<View>) {
    const t = useTranslator();
    const isOnCard = use(ListCardContext);
    return (
        <div className={cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')}>
            <p aria-live="polite" className="me-auto text-base font-medium first-letter:uppercase">
                {title}
            </p>
            <ButtonGroup>
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={t('table.calendar.previous')}
                    onClick={() => onVisit({ date: steppedDate(view, date, -1) })}
                >
                    <ChevronLeftIcon aria-hidden="true" className="rtl:rotate-180" />
                </Button>
                <Button variant="outline" onClick={() => onVisit({ date: undefined })}>
                    {t('table.calendar.today')}
                </Button>
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={t('table.calendar.next')}
                    onClick={() => onVisit({ date: steppedDate(view, date, 1) })}
                >
                    <ChevronRightIcon aria-hidden="true" className="rtl:rotate-180" />
                </Button>
            </ButtonGroup>
            <Segmented
                aria-label={t('table.calendar.view')}
                className="@max-xl/calendar:w-full"
                value={view}
                onValueChange={(next) => onView(next as View)}
            >
                {views.map((name) => (
                    <Segment key={name} value={name} className="@max-xl/calendar:flex-1">
                        {t(`table.calendar.${name}`)}
                    </Segment>
                ))}
            </Segmented>
        </div>
    );
}
