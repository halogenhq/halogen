import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { useResourceActions } from '@/components/actions/header-actions';
import { recordsTotal } from '@/components/data-table-pagination';
import { Button } from '@/components/ui/button';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { Action, ActionItem, Records, RecordActionState, Resource, TableQuery } from '@/types';

/** The parts of a TanStack table with `rowSelectionFeature` that the bar needs. */
type SelectableTable = {
    getSelectedRowIds: () => string[];
    getIsAllPageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};

type Props = {
    table: SelectableTable;
    selection: BulkSelection;
    resource: Resource;
    records: Records;
    query: TableQuery;
    base: string;
    runner: ActionRunner;
    /** What each of the toolbar's actions that run on no record is for the user, by name. */
    states: Record<string, RecordActionState>;
    /** Moves the focus once a bulk action clears the selection, since the selection's count and Clear are gone. */
    onDeselected: () => void;
};

const NO_STATE: RecordActionState = {};

/**
 * The table's toolbar: its actions, and once records are selected, their count and the banner that extends a selected
 * page to every matching record, unless the table selects the current page only or more records match than it may
 * select. A bulk action stays disabled until records are selected, and says so. The server runs one record by record,
 * skipping those it doesn't allow, and flashes how many it ran on and skipped. An action that runs on no record, such
 * as the export, runs as it does in a page's header.
 */
export function DataTableBulkBar({
    table,
    selection,
    resource,
    records,
    query,
    base,
    runner,
    states,
    onDeselected,
}: Props) {
    const t = useTranslator();
    const plural = new Intl.PluralRules(usePage().props.panel.locale);
    const resourceActions = useResourceActions(resource, runner);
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
        if (action.isResourceAction) {
            const denial = states[action.name]?.authorizationNotification;
            if (denial) return void toast({ status: 'danger', title: denial });
            return resourceActions.run(action, trigger);
        }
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
    const isRunning = (action: Action) =>
        action.isResourceAction ? resourceActions.isRunning(action) : runner.running === url(action);
    // A bulk action waits for a selection; an action that runs on no record shows when the user may run it.
    const waiting: RecordActionState = { disabled: true, tooltip: t('table.selection.none') };
    const stateOf = (action: Action) =>
        action.isResourceAction ? states[action.name] : count === 0 ? waiting : NO_STATE;
    const shown = (item: ActionItem) => ('group' in item ? actionsOf(item.group).some(stateOf) : !!stateOf(item));
    const items = resource.table.toolbarActions.filter(shown);
    if (items.length === 0 && count === 0) return null;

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
                {count > 0 && (
                    <>
                        <span className="font-medium">{t('table.selection.count', { count })}</span>
                        <Button variant="ghost" size="sm" onClick={clear}>
                            {t('actions.clear')}
                        </Button>
                    </>
                )}
                <div className="ml-auto flex flex-wrap items-center gap-2">
                    {items.map((item, index) =>
                        'group' in item ? (
                            <ActionGroupMenu
                                key={index}
                                group={item}
                                states={Object.fromEntries(
                                    actionsOf(item.group).map((action) => [action.name, stateOf(action)]),
                                )}
                                running={actionsOf(item.group).find(isRunning)?.name}
                                onRun={run}
                                bulk
                            />
                        ) : (
                            <ActionTrigger
                                key={item.name}
                                action={item}
                                state={stateOf(item)}
                                view="button"
                                bulk={!item.isResourceAction}
                                running={isRunning(item)}
                                onRun={(trigger) => run(item, trigger)}
                            />
                        ),
                    )}
                </div>
            </div>
            {resourceActions.dialog}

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
