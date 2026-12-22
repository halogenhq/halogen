import { defaultLayout, type Column, type ListLayout, type SortLevel, type Table } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { defaultLevels, levelParam, sortChoices } from '@halogenhq/core/table';
import { CalendarDaysIcon, KanbanIcon, Rows3Icon } from 'lucide-react';
import { useId, type ComponentProps } from 'react';
import { ColumnManager } from '@/components/table/column-manager';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { SavedViewsMenu } from '@/components/table/saved-views-menu';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { PopoverTitle } from '@/components/ui/popover';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

const ROWS = 'rows';

type Props = {
    table: Table;
    // The columns that the viewer shows, of which the sortable ones sort the list.
    columns: Column[];
    // In turn.
    sort: SortLevel[];
    // As the query string writes it (`-name` descending), or the default sort without one.
    onSort: (sort: string | undefined) => void;
    // None for the rows, and no `onLayout` for a table that offers no other layout.
    layout?: ListLayout;
    onLayout?: (layout: ListLayout | undefined) => void;
    group: SortLevel | null;
    onGroup: (group: SortLevel | null) => void;
    // When the table has a column to show or hide.
    columnManager?: Pick<ComponentProps<typeof ColumnManager>, 'layout' | 'measure' | 'title' | 'onApply'>;
    // When the panel keeps saved views.
    savedViews?: ComponentProps<typeof SavedViewsMenu>;
    // A narrow list shows its filters here rather than behind a button of their own.
    filters?: FiltersProps & { onApplied: () => void };
};

// In a popover, or in a bottom sheet on a phone.
export function DataTableView(props: Props) {
    const t = useTranslator();
    const { table } = props;
    const sortable = props.layout !== 'calendar' && props.columns.some((column) => column.sortable);
    return (
        <div className="flex flex-col gap-4">
            <PopoverTitle className="text-section-title">{t('table.view')}</PopoverTitle>
            {props.onLayout && <LayoutChoice {...props} />}
            {props.filters && <ViewFilters {...props.filters} />}
            {sortable && <SortSelect {...props} />}
            {!!table.groups?.length && !props.layout && <GroupSelect {...props} />}
            {(props.columnManager || props.savedViews) && (
                <div className="flex flex-wrap gap-2 [&>:not([popover])]:flex-1">
                    {props.columnManager && (
                        <ColumnManager
                            {...props.columnManager}
                            columns={table.columns}
                            defaultLayout={defaultLayout(table.columns, table.density ?? undefined)}
                            managerLayout={table.columnManagerLayout ?? undefined}
                            managerColumns={table.columnManagerColumns ?? undefined}
                        />
                    )}
                    {props.savedViews && <SavedViewsMenu {...props.savedViews} />}
                </div>
            )}
        </div>
    );
}

function ViewFilters({ onApplied, ...props }: FiltersProps & { onApplied: () => void }) {
    const t = useTranslator();
    const heading = useId();
    return (
        <section aria-labelledby={heading} className="flex flex-col gap-3">
            <div className="flex min-h-8 items-center justify-between gap-2">
                <h3 id={heading} className="font-medium">
                    {t('table.filters.label')}
                </h3>
                {Object.keys(props.values).length > 0 && (
                    <Button variant="link" size="sm" className="px-0 text-danger-text" onClick={props.onReset}>
                        {t('table.filters.reset')}
                    </Button>
                )}
            </div>
            <FiltersForm {...props} deferred={defersFilters(props.table, 'modal')} onApplied={onApplied} />
            <Separator />
        </section>
    );
}

function LayoutChoice({ table, layout, onLayout }: Props) {
    const t = useTranslator();
    const label = useId();
    const value = layout ?? ROWS;
    return (
        <div className="flex flex-col gap-2">
            <span id={label} className="text-sm font-medium">
                {t('table.list_layout.label')}
            </span>
            <ToggleGroup
                aria-labelledby={label}
                variant="outline"
                spacing={0}
                deselectable={false}
                className="w-full"
                value={[value]}
                onValueChange={([next]) => {
                    if (next !== undefined && next !== value)
                        onLayout?.(next === ROWS ? undefined : (next as ListLayout));
                }}
            >
                <ToggleGroupItem value={ROWS} className="flex-1">
                    <Rows3Icon aria-hidden="true" />
                    {t('table.list_layout.rows')}
                </ToggleGroupItem>
                {table.board && (
                    <ToggleGroupItem value="board" className="flex-1">
                        <KanbanIcon aria-hidden="true" />
                        {t('table.list_layout.board')}
                    </ToggleGroupItem>
                )}
                {table.calendar && (
                    <ToggleGroupItem value="calendar" className="flex-1">
                        <CalendarDaysIcon aria-hidden="true" />
                        {t('table.list_layout.calendar')}
                    </ToggleGroupItem>
                )}
            </ToggleGroup>
        </div>
    );
}

function LabelledSelect({
    label,
    items,
    value,
    onValueChange,
}: {
    label: string;
    items: { value: string; label: string }[];
    value: string;
    onValueChange: (value: string) => void;
}) {
    const id = useId();
    return (
        <div className="flex flex-col gap-2">
            <Label htmlFor={id}>{label}</Label>
            <Select items={items} value={value} onValueChange={(next) => onValueChange(next ?? '')}>
                <SelectTrigger id={id} className={cn('w-full', fieldSurface)}>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </div>
    );
}

// A sort of several levels that the headers made shows as a choice of its own.
function SortSelect({ table, columns, sort, onSort }: Props) {
    const t = useTranslator();
    const { choices, value } = sortChoices(columns, sort, defaultLevels(table), t);
    return (
        <LabelledSelect
            label={t('table.sort.label')}
            items={choices}
            value={value}
            onValueChange={(next) => onSort(next || undefined)}
        />
    );
}

function GroupSelect({ table, group, onGroup }: Props) {
    const t = useTranslator();
    const levels = (table.groups ?? []).flatMap((spec) =>
        [false, true].map((descending) => ({
            level: { name: spec.name, descending },
            label: t(descending ? 'table.sort.descending' : 'table.sort.ascending', {
                label: spec.label,
            }),
        })),
    );
    return (
        <LabelledSelect
            label={t('table.group.label')}
            items={[
                { value: '', label: t('table.group.none') },
                ...levels.map(({ level, label }) => ({ value: levelParam(level), label })),
            ]}
            value={group ? levelParam(group) : ''}
            onValueChange={(next) => onGroup(levels.find(({ level }) => levelParam(level) === next)?.level ?? null)}
        />
    );
}
