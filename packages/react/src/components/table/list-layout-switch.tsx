import type { ListLayout, Table } from '@halogenhq/core';
import { CalendarDaysIcon, KanbanIcon, Rows3Icon } from 'lucide-react';
import { useId } from 'react';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const ROWS = 'rows';

// Its tooltip renders after it, which would keep the registry's group from rounding the last segment.
const SEGMENT = 'w-8 last-of-type:rounded-e-lg!';

type Props = {
    table: Pick<Table, 'board' | 'calendar'>;
    // None for the rows.
    layout?: ListLayout;
    onLayout: (layout: ListLayout | undefined) => void;
    // A toolbar's switch shows the icons alone, whose tooltips name them.
    compact?: boolean;
};

export function ListLayoutSwitch({ table, layout, onLayout, compact = false }: Props) {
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
            <span id={label} className={cn('text-sm font-medium', compact && 'sr-only')}>
                {t('table.list_layout.label')}
            </span>
            <Segmented
                aria-labelledby={label}
                className={cn(!compact && 'w-full')}
                value={value}
                onValueChange={(next) => onLayout(next === ROWS ? undefined : (next as ListLayout))}
            >
                {choices.map(({ value, label, icon: LayoutIcon }) =>
                    compact ? (
                        <NameTip key={value} name={label} render={<Segment value={value} className={SEGMENT} />}>
                            <LayoutIcon aria-hidden="true" />
                        </NameTip>
                    ) : (
                        <Segment key={value} value={value} className="flex-1">
                            <LayoutIcon aria-hidden="true" />
                            {label}
                        </Segment>
                    ),
                )}
            </Segmented>
        </div>
    );
}
