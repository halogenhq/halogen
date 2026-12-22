import type { ListLayout, Table } from '@halogenhq/core';
import { CalendarDaysIcon, KanbanIcon, Rows3Icon } from 'lucide-react';
import { useId } from 'react';
import { Tip } from '@/components/patterns/tip';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const ROWS = 'rows';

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
            <ToggleGroup
                aria-labelledby={label}
                variant="outline"
                spacing={0}
                deselectable={false}
                className={cn(!compact && 'w-full')}
                value={[value]}
                onValueChange={([next]) => {
                    if (next !== undefined && next !== value)
                        onLayout(next === ROWS ? undefined : (next as ListLayout));
                }}
            >
                {choices.map(({ value, label, icon: LayoutIcon }) =>
                    compact ? (
                        <Tip
                            key={value}
                            type="label"
                            text={label}
                            render={
                                <ToggleGroupItem
                                    value={value}
                                    className="h-control w-control px-0 data-pressed:selected-segment"
                                />
                            }
                        >
                            <LayoutIcon aria-hidden="true" />
                        </Tip>
                    ) : (
                        <ToggleGroupItem key={value} value={value} className="flex-1 data-pressed:selected-segment">
                            <LayoutIcon aria-hidden="true" />
                            {label}
                        </ToggleGroupItem>
                    ),
                )}
            </ToggleGroup>
        </div>
    );
}
