import type {
    Action,
    BulkActionNames,
    RecordActionState,
    Records,
    RecordVersions,
    Resource,
    TableQuery,
} from '@halogenhq/core';
import { filterParams } from '@halogenhq/core/filters';
import { isOfferedOnPage, recordsTotal, selectionCount } from '@halogenhq/core/table';
import { usePage } from '@inertiajs/react';
import { Fragment, useEffect, useRef } from 'react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { useResourceActions } from '@/components/actions/header-actions';
import { SelectionBar } from '@/components/patterns/selection-bar';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { DropdownMenuGroup, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { useTranslator } from '@/lib/i18n';
import { optimisticRows } from '@/lib/optimistic-rows';
import { toast } from '@/lib/toast';

/** The parts of a TanStack table with `rowSelectionFeature` that the bar needs. */
type SelectableTable = {
    getSelectedRowIds: () => string[];
    getIsAllPageRowsSelected: () => boolean;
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
    /** The version of each record of the page that a bulk action requiring versions may select. */
    versions: RecordVersions;
    /** The names of the bulk actions that each record of the page allows, by route key. */
    allowed: BulkActionNames;
    /**
     * The page prop that holds the table when another page embeds it, such as a relation manager's, whose rows an
     * optimistic bulk action shows its outcome in. A list's rows are the page's own `records`.
     */
    tableProp?: string;
    /** Moves the focus once the selection is cleared, since the selection bar, with its count and Clear, is gone. */
    onDeselected: () => void;
};

const NO_STATE: RecordActionState = {};

/**
 * The toolbar's actions, in the list's toolbar, or while records are selected, the selection bar in its place.
 *
 * The toolbar's actions that run on no record, such as the export, run as they do in a page's header, in a toolbar that
 * moves those that don't fit into its "More" menu. The bulk actions show only once records are selected, in the
 * selection bar, which takes the toolbar's row, as tall as it is, so that selecting a row never moves the rows. It
 * counts the selection, offers to extend a selected page to every matching record, unless the table selects the
 * current page only or more records match than it may select, and holds the bulk actions in a toolbar of its own. A
 * row deselected once every matching record is selected stays out of the run, which sends the deselected rows' keys as
 * `except`. The server runs a bulk action record by record, rejecting those it doesn't allow, and flashes how many it
 * ran on and which it didn't.
 *
 * A bulk action that requires versions sends each selected row's version as its page showed it, so that the server
 * rejects a record changed since. Every matching record carries none, so such an action stays disabled, with a hint,
 * while every matching record is selected.
 *
 * A bulk action with an `optimistic` patch shows it at once over each selected row of the page that allows the action,
 * every row of the page but those deselected when every matching record is selected, until the server answers with the
 * records as saved.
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
    versions,
    allowed,
    tableProp,
    onDeselected,
}: Props) {
    const t = useTranslator();
    const plural = new Intl.PluralRules(usePage().props.panel.locale);
    const resourceActions = useResourceActions(resource, runner, base);
    const { allMatching, selectAll, except, clear } = selection;
    const selected = table.getSelectedRowIds();
    // The versions of the rows of each page the selection went through, which a selection on another page keeps.
    const seen = useRef<RecordVersions>({});
    useEffect(() => {
        Object.assign(seen.current, versions);
    }, [versions]);
    const total = recordsTotal(records, resource.table.countLimit);
    const count = selectionCount(selection.selection, total, selected.length);
    // The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
    const label = (count: number) =>
        t('table.records', {
            count,
            label: plural.select(count) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
        });

    // With every matching record selected, the searches, filters and tab of the query string pick the records.
    const params = new URLSearchParams();
    if (query.search) params.set('search', query.search);
    if (query.tab) params.set('tab', query.tab);
    for (const [name, value] of Object.entries(query.searchColumns)) params.set(`search_columns[${name}]`, value);
    for (const [name, value] of Object.entries(query.filters))
        for (const [key, item] of filterParams(`filter[${name}]`, value)) params.append(key, item);
    const url = (action: Action) => {
        const url = `${base}/bulk-actions/${encodeURIComponent(action.name)}`;
        return allMatching && params.size ? `${url}?${params}` : url;
    };
    const run = (action: Action, trigger: HTMLElement | null) => {
        if (action.resourceAction) {
            const denial = states[action.name]?.authorizationNotification;
            if (denial) return void toast({ status: 'danger', title: denial });
            return resourceActions.run(action, trigger);
        }
        // The bulk export opens the export's dialog, whose file holds the selection, or every matching record.
        if (builtinName(action) === 'export') {
            return resourceActions.exportSelection(allMatching ? { except, count } : { keys: selected, count });
        }
        const keys = { keys: selected };
        const chosen = action.requiresVersion
            ? {
                  ...keys,
                  versions: Object.fromEntries(selected.flatMap((key) => versionOf(seen.current, key))),
              }
            : keys;
        const options: RunOptions = {
            selection: allMatching ? { all: true, except } : chosen,
            // A modal without a heading of its own names what the action runs on, and the built-in delete what goes.
            heading: action.modalHeading
                ? undefined
                : t('actions.modal.heading_records', {
                      label: actionLabel(action, t, true),
                      records: label(count),
                  }),
            onSuccess: () => {
                if (!action.deselectRecordsAfterCompletion) return;
                clear();
                onDeselected();
            },
        };
        if (action.optimistic) {
            const chosen = (key: string) => (allMatching ? !except.includes(key) : selected.includes(key));
            options.optimistic = optimisticRows(
                resource.recordRouteKeyName,
                (key) => chosen(key) && (allowed[key]?.includes(action.name) ?? false),
                action.optimistic,
                tableProp,
            );
        }
        if (builtinName(action) === 'delete') {
            options.heading = t('table.bulk_delete.heading', {
                records: label(count),
            });
            options.description = t('table.bulk_delete.description', {
                label: resource.pluralModelLabel,
            });
            options.submit = t('table.bulk_delete.submit', { records: label(count) });
        }
        runner.run(action, url(action), trigger, options);
    };
    const isRunning = (action: Action) =>
        action.resourceAction ? resourceActions.isRunning(action) : runner.running === url(action);
    const rowsOnly: RecordActionState = {
        disabled: true,
        tooltip: t('table.selection.rows_only'),
    };
    const selectedState = (action: Action) => (allMatching && action.requiresVersion ? rowsOnly : NO_STATE);

    const pageCount = records.data.length;
    // The bar offers every matching record only when a bulk action may run on that many.
    const { selectCurrentPageOnly, maxSelectableRecords } = resource.table;
    const canSelectAll =
        !allMatching &&
        !selectCurrentPageOnly &&
        total !== null &&
        total > pageCount &&
        total <= maxSelectableRecords &&
        table.getIsAllPageRowsSelected();

    // A toolbar's action is the row's height, and a bulk action the small one, which the selection bar pads.
    const actionItem = (action: Action, state: RecordActionState, bulk: boolean): ToolbarItem => ({
        key: action.name,
        control: (
            <ActionTrigger
                action={{ ...action, size: action.size ?? (bulk ? 'sm' : 'md') }}
                state={state}
                view="button"
                bulk={bulk}
                running={isRunning(action)}
                onRun={(element) => run(action, element)}
            />
        ),
        menuItem: (
            <ActionMenuItem
                action={action}
                state={state}
                bulk={bulk}
                running={isRunning(action)}
                onRun={() => run(action, null)}
            />
        ),
    });

    if (count === 0) {
        // The actions that run on no record, alone or in groups of their own, show when the user may run them.
        const own = (action: Action) => (action.resourceAction && states[action.name] ? [action] : []);
        const items = resource.table.toolbarActions.flatMap((item, index): ToolbarItem[] => {
            const actions = 'group' in item ? actionsOf(item.group) : [item];
            const shown = actions.flatMap(own);
            // A group of bulk actions too gives its bulk actions to the selection bar, and its others to the toolbar.
            if (!('group' in item) || !actions.every((action) => action.resourceAction))
                return shown.map((action) => actionItem(action, states[action.name], false));
            if (!shown.length) return [];
            return [
                {
                    key: `group-${index}`,
                    control: (
                        <ActionGroupMenu
                            group={{ ...item, size: item.size ?? 'md' }}
                            states={states}
                            running={actions.find(isRunning)?.name}
                            onRun={run}
                        />
                    ),
                    menuItem: (
                        <DropdownMenuGroup>
                            {item.label && <DropdownMenuLabel>{item.label}</DropdownMenuLabel>}
                            {shown.map((action) => (
                                <Fragment key={action.name}>
                                    {actionItem(action, states[action.name], false).menuItem}
                                </Fragment>
                            ))}
                        </DropdownMenuGroup>
                    ),
                },
            ];
        });
        return (
            <>
                {items.length > 0 && (
                    <Toolbar items={items} label={t('table.actions.label')} className="flex-1 justify-end" />
                )}
                {resourceActions.dialog}
            </>
        );
    }

    const bulkActions = actionsOf(resource.table.toolbarActions).filter(
        (action) => !action.resourceAction && isOfferedOnPage(builtinName(action), action.name, allowed),
    );
    return (
        <>
            <SelectionBar
                className="flex-1"
                label={t('table.selection.bar', { label: resource.pluralModelLabel })}
                count={
                    !allMatching
                        ? t('table.selection.count', { count })
                        : except.length && total !== null
                          ? t('table.selection.all_matching_except', { count, records: label(total) })
                          : t('table.selection.all_matching', { records: label(count) })
                }
                selectAll={
                    canSelectAll
                        ? {
                              label: t('table.selection.select_all', { records: label(total ?? 0) }),
                              onSelect: selectAll,
                          }
                        : undefined
                }
                actions={bulkActions.map((action) => actionItem(action, selectedState(action), true))}
                onClear={() => {
                    clear();
                    onDeselected();
                }}
            />
            {resourceActions.dialog}
        </>
    );
}

/** The version of the record `key`, as an entry, when its row showed one. */
function versionOf(versions: RecordVersions, key: string): [string, number | string][] {
    return Object.hasOwn(versions, key) ? [[key, versions[key]]] : [];
}
