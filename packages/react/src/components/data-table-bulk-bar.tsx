import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { recordsTotal } from '@/components/data-table-pagination';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { useTranslator } from '@/lib/i18n';
import type { Action, Records, RecordActionState, Resource, TableQuery } from '@/types';

/** The parts of a TanStack table and row with `rowSelectionFeature` that selection needs. */
type SelectableTable = {
    getSelectedRowIds: () => string[];
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = { getIsSelected: () => boolean; toggleSelected: (value?: boolean) => void };

export function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const t = useTranslator();
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label={t('table.selection.select_page')}
            checked={all}
            indeterminate={!all && table.getIsSomePageRowsSelected()}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked)}
        />
    );
}

export function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    const t = useTranslator();
    return (
        <Checkbox
            aria-label={t('table.selection.select_row')}
            checked={row.getIsSelected()}
            onCheckedChange={(checked) => row.toggleSelected(checked)}
        />
    );
}

type Props = {
    table: SelectableTable;
    selection: BulkSelection;
    resource: Resource;
    records: Records;
    query: TableQuery;
    base: string;
    runner: ActionRunner;
    /** Moves the focus once a bulk action clears the selection, since the bar and its buttons are gone. */
    onDeselected: () => void;
};

const NO_STATE: RecordActionState = {};

/**
 * The selection's count and the table's bulk actions, with the banner that extends a selected page to every matching
 * record, unless the table selects the current page only or more records match than it may select. The server runs an action record by record, skipping those it doesn't allow, and flashes how many it ran
 * on and skipped.
 */
export function DataTableBulkBar({ table, selection, resource, records, query, base, runner, onDeselected }: Props) {
    const t = useTranslator();
    const plural = new Intl.PluralRules(usePage().props.panel.locale);
    const { allMatching, setAllMatching, clear } = selection;
    const selected = table.getSelectedRowIds();
    const total = recordsTotal(records);
    const count = allMatching && total !== null ? total : selected.length;
    // The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
    const label = (count: number) =>
        t('table.records', {
            count,
            label: plural.select(count) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
        });

    useEffect(() => {
        if (allMatching && !table.getIsAllPageRowsSelected()) table.toggleAllPageRowsSelected(true);
    }, [allMatching, records.data]);

    if (count === 0) return null;

    // With every matching record selected, the search and filters of the query string pick the records.
    const params = new URLSearchParams();
    if (query.search) params.set('search', query.search);
    for (const [name, value] of Object.entries(query.filters)) {
        if (Array.isArray(value)) for (const item of value) params.append(`filter[${name}][]`, item);
        else params.set(`filter[${name}]`, value);
    }
    const url = (action: Action) => {
        const url = `${base}/bulk-actions/${encodeURIComponent(action.name)}`;
        return allMatching && params.size ? `${url}?${params}` : url;
    };
    const run = (action: Action, trigger: HTMLElement | null) => {
        const options: RunOptions = {
            selection: allMatching ? { all: true } : { keys: selected },
            onSuccess: () => {
                if (!action.deselectRecordsAfterCompletion) return;
                clear();
                onDeselected();
            },
        };
        if (builtinName(action) === 'delete') {
            options.heading = t('table.bulk_delete.heading', { records: label(count) });
            options.description = t('table.bulk_delete.description', { label: resource.pluralModelLabel });
        }
        runner.run(action, url(action), trigger, options);
    };

    const pageCount = records.data.length;
    // The banner offers every matching record only when a bulk action may run on that many.
    const { selectCurrentPageOnly, maxSelectableRecords } = resource.table;
    const canSelectAll =
        !allMatching &&
        !selectCurrentPageOnly &&
        total !== null &&
        total > pageCount &&
        total <= maxSelectableRecords &&
        table.getIsAllPageRowsSelected();

    return (
        <div className="flex flex-col gap-2">
            <div className="flex flex-wrap items-center gap-2 rounded-lg border bg-muted/50 px-3 py-2 text-sm">
                <span className="font-medium">{t('table.selection.count', { count })}</span>
                <Button variant="ghost" size="sm" onClick={clear}>
                    {t('actions.clear')}
                </Button>
                <div className="ml-auto flex flex-wrap items-center gap-2">
                    {resource.table.toolbarActions.map((item, index) =>
                        'group' in item ? (
                            <ActionGroupMenu
                                key={index}
                                group={item}
                                actions={item.group}
                                states={Object.fromEntries(item.group.map((action) => [action.name, NO_STATE]))}
                                running={item.group.find((action) => runner.running === url(action))?.name}
                                onRun={run}
                                bulk
                            />
                        ) : (
                            <ActionTrigger
                                key={item.name}
                                action={item}
                                state={NO_STATE}
                                view="button"
                                bulk
                                running={runner.running === url(item)}
                                onRun={(trigger) => run(item, trigger)}
                            />
                        ),
                    )}
                </div>
            </div>

            {(canSelectAll || allMatching) && (
                <div className="flex flex-wrap items-center justify-center gap-1 rounded-lg bg-muted px-3 py-2 text-sm">
                    {allMatching ? (
                        <>
                            <span>{t('table.selection.all_matching', { records: label(count) })}</span>
                            <Button variant="link" size="sm" onClick={clear}>
                                {t('table.selection.clear')}
                            </Button>
                        </>
                    ) : (
                        <>
                            <span>{t('table.selection.all_on_page', { records: label(pageCount) })}</span>
                            <Button variant="link" size="sm" onClick={() => setAllMatching(true)}>
                                {t('table.selection.select_all', { records: label(total ?? 0) })}
                            </Button>
                        </>
                    )}
                </div>
            )}
        </div>
    );
}
