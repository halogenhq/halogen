import type { ListLayout, Table } from '@halogenhq/core';
import { CalendarDaysIcon, KanbanIcon, Rows3Icon } from 'lucide-react';
import { useId } from 'react';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { useTranslator } from '@/lib/i18n';

const ROWS = 'rows';

type Props = {
    table: Pick<Table, 'board' | 'calendar'>;
    // None for the rows.
    layout?: ListLayout;
    onLayout: (layout: ListLayout | undefined) => void;
};

export function ListLayoutSwitch({ table, layout, onLayout }: Props) {
    const t = useTranslator();
    const label = useId();
    const value = layout ?? ROWS;
    const choices = [
        { value: ROWS, label: t('table.list_layout.rows'), icon: Rows3Icon, isOffered: true },
        { value: 'board', label: t('table.list_layout.board'), icon: KanbanIcon, isOffered: !!table.board },
        {
            value: 'calendar',
            label: t('table.list_layout.calendar'),
            icon: CalendarDaysIcon,
            isOffered: !!table.calendar,
        },
    ].filter((choice) => choice.isOffered);
    return (
        <div className="flex flex-col gap-2">
            <span id={label} className="text-sm font-medium">
                {t('table.list_layout.label')}
            </span>
            <Segmented
                aria-labelledby={label}
                className="w-full"
                value={value}
                onValueChange={(next) => onLayout(next === ROWS ? undefined : (next as ListLayout))}
            >
                {choices.map(({ value, label, icon: LayoutIcon }) => (
                    <Segment key={value} value={value} className="flex-1">
                        <LayoutIcon aria-hidden="true" />
                        {label}
                    </Segment>
                ))}
            </Segmented>
        </div>
    );
}
