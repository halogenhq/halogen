import { defaultLayout, type Column, type SortLevel, type Table } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { defaultLevels, levelParam, sortChoices } from '@halogenhq/core/table';
import { useId, type ComponentProps } from 'react';
import { ColumnManager } from '@/components/table/column-manager';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { SavedViewsMenu } from '@/components/table/saved-views-menu';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { PopoverTitle } from '@/components/ui/popover';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

type Props = {
    /** The list's table, whose default sort, groups and columns the view offers. */
    table: Table;
    /** The columns that the viewer shows, of which the sortable ones sort the list. */
    columns: Column[];
    /** The levels that the list is sorted by, in turn. */
    sort: SortLevel[];
    /** Sorts by `sort`, as the query string writes it (`-name` descending), or by default. */
    onSort: (sort: string | undefined) => void;
    /** The group that the list's records are grouped by, if any, and its direction. */
    group: SortLevel | null;
    onGroup: (group: SortLevel | null) => void;
    /** The viewer's layout, which the column manager changes, when the table has a column to show or hide. */
    columnManager?: Pick<ComponentProps<typeof ColumnManager>, 'layout' | 'measure' | 'title' | 'onApply'>;
    /** The saved views' menu, when the panel keeps saved views. */
    savedViews?: ComponentProps<typeof SavedViewsMenu>;
    /** The filters of a narrow list, which shows them here rather than behind a button of their own. */
    filters?: FiltersProps & { onApplied: () => void };
};

/**
 * What the list's View button opens, in a popover or a phone's bottom sheet: on a narrow list its filters, then the
 * sort and the group, each a select under its visible label that shows the list's own, the column manager and the
 * saved views.
 */
export function DataTableView(props: Props) {
    const t = useTranslator();
    const { table } = props;
    const sortable = props.columns.some((column) => column.sortable);
    return (
        <div className="flex flex-col gap-4">
            <PopoverTitle className="text-section-title">{t('table.view')}</PopoverTitle>
            {props.filters && <ViewFilters {...props.filters} />}
            {sortable && <SortSelect {...props} />}
            {!!table.groups?.length && <GroupSelect {...props} />}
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

/** The list's filters, headed "Filters" with a Reset once one applies, over a line that parts them from the rest. */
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

/** A select under its visible label. */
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

/**
 * The list's sort, the same for rows and cards: the default order, or a sortable column either way. A sort of several
 * levels that the headers made shows as a choice of its own.
 */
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

/** The list's group: none, or each of the table's groups, ascending or descending. */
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
