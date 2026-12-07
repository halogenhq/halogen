import type {
    Action,
    ActionItem,
    RecordActionState,
    Records,
    RecordVersions,
    Resource,
    TableQuery,
} from '@halogenhq/core';
import { filterParams } from '@halogenhq/core/filters';
import { recordsTotal, selectionCount } from '@halogenhq/core/table';
import { usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { XIcon } from 'lucide-react';
import { useRef } from 'react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { useResourceActions } from '@/components/actions/header-actions';
import { Button } from '@/components/ui/button';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { useTranslator } from '@/lib/i18n';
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
    /** Moves the focus once a bulk action clears the selection, since the selection's count and Clear are gone. */
    onDeselected: () => void;
};

const NO_STATE: RecordActionState = {};

/** The most bulk actions that the selection bar shows as buttons; with more, the first two and a menu of the rest. */
const SHOWN_BULK_ACTIONS = 3;

/**
 * The table's toolbar and its selection bar.
 *
 * The toolbar, above the table, holds the toolbar's actions: an action that runs on no record, such as the export,
 * runs as it does in a page's header, and a bulk action waits, disabled with a hint, until records are selected.
 *
 * Once records are selected, the selection bar takes the bulk actions over, out of the page's flow, so that selecting
 * a row never moves the rows: it floats over the table's top and stays in view as the page scrolls, and on a touch
 * screen or a phone it sits at the bottom of the screen. It counts the selection, offers to extend a selected page to
 * every matching record, unless the table selects the current page only or more records match than it may select, and
 * shows two or three bulk actions as buttons, with the rest in a menu. A row deselected once every matching record is
 * selected stays out of the run, which sends the deselected rows' keys as `except`. The server runs a bulk action record by record,
 * rejecting those it doesn't allow, and flashes how many it ran on and which it didn't.
 *
 * A bulk action that requires versions sends each selected row's version as its page showed it, so that the server
 * rejects a record changed since. Every matching record carries none, so such an action stays disabled, with a hint,
 * while every matching record is selected.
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
    onDeselected,
}: Props) {
    const t = useTranslator();
    const plural = new Intl.PluralRules(usePage().props.panel.locale);
    const resourceActions = useResourceActions(resource, runner);
    const { allMatching, selectAll, except, clear } = selection;
    const selected = table.getSelectedRowIds();
    // The versions of the rows of each page the selection went through, which a selection on another page keeps.
    const seen = useRef<RecordVersions>({});
    Object.assign(seen.current, versions);
    const total = recordsTotal(records, resource.table.countLimit);
    const count = selectionCount(selection.selection, total, selected.length);
    // The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
    const label = (count: number) =>
        t('table.records', {
            count,
            label: plural.select(count) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
        });

    // With every matching record selected, the searches and filters of the query string pick the records.
    const params = new URLSearchParams();
    if (query.search) params.set('search', query.search);
    for (const [name, value] of Object.entries(query.searchColumns)) params.set(`search_columns[${name}]`, value);
    for (const [name, value] of Object.entries(query.filters))
        for (const [key, item] of filterParams(`filter[${name}]`, value)) params.append(key, item);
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
        action.isResourceAction ? resourceActions.isRunning(action) : runner.running === url(action);
    // A bulk action waits for a selection; an action that runs on no record shows when the user may run it.
    const waiting: RecordActionState = {
        disabled: true,
        tooltip: t('table.selection.none'),
    };
    const rowsOnly: RecordActionState = {
        disabled: true,
        tooltip: t('table.selection.rows_only'),
    };
    const selectedState = (action: Action) => (allMatching && action.requiresVersion ? rowsOnly : NO_STATE);
    const stateOf = (action: Action) =>
        action.isResourceAction ? states[action.name] : count === 0 ? waiting : selectedState(action);
    const shown = (item: ActionItem) => ('group' in item ? actionsOf(item.group).some(stateOf) : !!stateOf(item));
    const items = resource.table.toolbarActions.filter(shown);
    const isBulk = (item: ActionItem) =>
        'group' in item ? actionsOf(item.group).every((action) => !action.isResourceAction) : !item.isResourceAction;
    const bulkActions = actionsOf(resource.table.toolbarActions).filter((action) => !action.isResourceAction);
    const [buttons, overflow] =
        bulkActions.length <= SHOWN_BULK_ACTIONS
            ? [bulkActions, []]
            : [bulkActions.slice(0, SHOWN_BULK_ACTIONS - 1), bulkActions.slice(SHOWN_BULK_ACTIONS - 1)];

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

    const trigger = (item: ActionItem, index: number) =>
        'group' in item ? (
            <ActionGroupMenu
                key={index}
                group={item}
                states={Object.fromEntries(actionsOf(item.group).map((action) => [action.name, stateOf(action)]))}
                running={actionsOf(item.group).find(isRunning)?.name}
                onRun={run}
                bulk
            />
        ) : (
            <ActionTrigger
                key={item.name}
                action={item}
                state={stateOf(item) ?? NO_STATE}
                view="button"
                bulk={!item.isResourceAction}
                running={isRunning(item)}
                onRun={(element) => run(item, element)}
            />
        );

    return (
        <>
            {items.length > 0 && (
                <div className="flex flex-wrap items-center justify-end gap-2">
                    {items.map((item, index) =>
                        // The selection bar runs the bulk actions while records are selected; their places here stay.
                        isBulk(item) && count > 0 ? (
                            <span key={index} className="invisible" aria-hidden>
                                {trigger(item, index)}
                            </span>
                        ) : (
                            trigger(item, index)
                        ),
                    )}
                </div>
            )}
            {resourceActions.dialog}

            {/* Out of the page's flow: the gap before it is taken back, so the table starts where it would. */}
            <div className="sticky top-16 z-20 -mt-4 h-0">
                {count > 0 && (
                    <div
                        role="region"
                        aria-label={t('table.selection.bar', {
                            label: resource.pluralModelLabel,
                        })}
                        className={cn(
                            'absolute end-2 top-6 flex max-w-[calc(100%-1rem)] flex-wrap items-center gap-x-3 gap-y-1 rounded-lg border border-border-strong bg-popover py-1 ps-3 pe-1 text-sm text-popover-foreground shadow-lg',
                            'max-sm:fixed max-sm:inset-x-3 max-sm:top-auto max-sm:bottom-[calc(--spacing(3)+env(safe-area-inset-bottom))] max-sm:max-w-none',
                            'pointer-coarse:fixed pointer-coarse:inset-x-3 pointer-coarse:top-auto pointer-coarse:bottom-[calc(--spacing(3)+env(safe-area-inset-bottom))] pointer-coarse:max-w-none',
                        )}
                    >
                        <span role="status" className="font-medium tabular-nums">
                            {!allMatching
                                ? t('table.selection.count', { count })
                                : except.length && total !== null
                                  ? t('table.selection.all_matching_except', {
                                        count,
                                        records: label(total),
                                    })
                                  : t('table.selection.all_matching', {
                                        records: label(count),
                                    })}
                        </span>
                        {canSelectAll && (
                            <Button variant="link" size="sm" className="px-0" onClick={selectAll}>
                                {t('table.selection.select_all', {
                                    records: label(total ?? 0),
                                })}
                            </Button>
                        )}
                        <div className="ms-auto flex items-center gap-1">
                            {buttons.map((action) => (
                                <ActionTrigger
                                    key={action.name}
                                    action={action}
                                    state={selectedState(action)}
                                    view="button"
                                    bulk
                                    running={isRunning(action)}
                                    onRun={(element) => run(action, element)}
                                />
                            ))}
                            {overflow.length > 0 && (
                                <ActionGroupMenu
                                    group={{ group: overflow, label: t('table.selection.more') }}
                                    states={Object.fromEntries(
                                        overflow.map((action) => [action.name, selectedState(action)]),
                                    )}
                                    running={overflow.find(isRunning)?.name}
                                    onRun={run}
                                    bulk
                                />
                            )}
                            <Button
                                variant="ghost"
                                size="icon-sm"
                                aria-label={t('table.selection.clear')}
                                onClick={() => {
                                    clear();
                                    onDeselected();
                                }}
                            >
                                <XIcon />
                            </Button>
                        </div>
                    </div>
                )}
            </div>
        </>
    );
}

/** The version of the record `key`, as an entry, when its row showed one. */
function versionOf(versions: RecordVersions, key: string): [string, number | string][] {
    return Object.hasOwn(versions, key) ? [[key, versions[key]]] : [];
}
