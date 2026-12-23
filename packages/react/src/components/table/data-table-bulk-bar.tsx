import {
    builtinLabel,
    builtinName,
    listUrl,
    type Action,
    type BulkActionNames,
    type RecordActionState,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import { offerContext } from '@halogenhq/core/assistant-context';
import { actionsOf, linkedAction, optimisticRows, type RunOptions } from '@halogenhq/core/action-run';
import {
    bulkActionUrl,
    bulkSelection,
    isInSelection,
    isOfferedOnPage,
    recordsTotal,
    selectionCount,
    type Selection,
} from '@halogenhq/core/table';
import { Fragment, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { actionLabel } from '@/components/actions/builtin-actions';
import { isDestructive, linkedOnNone, useResourceActions } from '@/components/actions/header-actions';
import { isPlacedOutside } from '@/components/actions/record-actions';
import { SelectionBar } from '@/components/patterns/selection-bar';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { DropdownMenuGroup, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
import { useActionLink } from '@/hooks/use-action-link';
import type { Slot } from '@/hooks/use-slot';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';

type Props = {
    selection: Selection;
    resource: Resource;
    records: Records;
    query: TableQuery;
    // Of a table that another page embeds, such as a relation manager's, in place of the list's own.
    url?: string;
    runner: ActionRunner;
    // By the name of each toolbar action that runs on no record.
    states: Record<string, RecordActionState>;
    // By the record's route key.
    allowed: BulkActionNames;
    // The page prop of a table that another page embeds, such as a relation manager's, whose rows show an optimistic
    // bulk action's outcome. A list's rows are the page's own `records`.
    tableProp?: string;
    // Where the selection bar shows: over the table's header, or in the row above the cards.
    bar: Slot;
    // Whether it offers the page's records, where no checkbox selects them.
    offersPage?: boolean;
    onClear: () => void;
    // Moves the focus once an action's success clears the selection, since the bar that it ran from is gone.
    onDeselected: () => void;
};

const NO_STATE: RecordActionState = {};

// The toolbar's own actions, which stay in its row, and the bulk actions, which the selection bar shows. A row deselected
// once every matching record is selected goes in the run's `except`. A bulk action that requires versions
// sends each selected row's version as its page showed it, so that the server rejects a record changed since; every
// matching record carries none, so such an action stays disabled while they are all selected.
export function DataTableBulkBar({
    selection,
    resource,
    records,
    query,
    url: embeddedUrl,
    runner,
    states,
    allowed,
    tableProp,
    bar,
    offersPage,
    onClear,
    onDeselected,
}: Props) {
    const t = useTranslator();
    const panel = usePanel();
    const plural = new Intl.PluralRules(panel.locale);
    const base = embeddedUrl ?? listUrl(panel.path, resource);
    const resourceActions = useResourceActions(resource, runner, embeddedUrl);
    const shown = useSnapshot(selection, (snapshot) => snapshot);
    const { allMatching, except } = shown;
    const place = useSnapshot(bar, (element) => element);
    const total = recordsTotal(records, resource.table.countLimit);
    const count = selectionCount(shown, total);
    // A list's selection is a chip of the assistant's, off until the user turns it on, which shares the selection as it
    // is when the message goes. Its words stay as the selection changes, so that the chip stays as the user set it.
    const isShared = count > 0 && tableProp === undefined;
    const { slug, pluralModelLabel } = resource;
    useEffect(() => {
        if (!isShared) return;
        return offerContext({
            type: 'selection',
            resource: slug,
            label: t('assistant.context.selection', { label: pluralModelLabel }),
            read: () => ({
                type: 'selection',
                resource: slug,
                selection: bulkSelection(selection.getSnapshot()),
                query: window.location.search.slice(1),
            }),
        });
    }, [isShared, slug, pluralModelLabel, selection, t]);
    // The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
    const label = (count: number) =>
        t('table.records', {
            count,
            label: plural.select(count) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
        });

    const url = (action: Action) => bulkActionUrl(base, action, query, allMatching);
    const run = (action: Action, trigger: HTMLElement | null, chosen = shown) => {
        const { allMatching, except, keys } = chosen;
        const count = selectionCount(chosen, total);
        if (action.resourceAction) {
            const denial = states[action.name]?.authorizationNotification;
            if (denial) return void toast({ status: 'danger', title: denial });
            return resourceActions.run(action, trigger);
        }
        // The bulk export opens the export's dialog, whose file holds the selection, or every matching record.
        if (builtinName(action) === 'export') {
            return resourceActions.exportSelection(
                allMatching ? { action, except, count } : { action, keys: [...keys], count },
            );
        }
        const options: RunOptions = {
            selection: bulkSelection(chosen, action.requiresVersion ? selection.versions() : undefined),
            // A modal without a heading of its own names what the action runs on, and the built-in delete what goes.
            heading: t('actions.modal.heading_records', {
                label: actionLabel(action, t, true),
                records: label(count),
            }),
            onSuccess: () => {
                if (!action.deselectRecordsAfterCompletion) return;
                selection.clear();
                onDeselected();
            },
        };
        if (action.optimistic) {
            options.optimistic = optimisticRows(
                resource.recordRouteKeyName,
                (key) => isInSelection(chosen, key) && (allowed[key]?.includes(action.name) ?? false),
                action.optimistic,
                tableProp,
            );
        }
        const builtin = builtinName(action);
        if (builtin === 'delete' || builtin === 'force-delete') {
            options.description = t('table.bulk_delete.description', {
                label: resource.pluralModelLabel,
            });
            // A delete that the trash can undo asks for no confirmation.
            if (allMatching && action.requiresConfirmation) options.countToType = count;
            if (builtin === 'delete' && builtinLabel(action, t) !== undefined) {
                options.heading = t('table.bulk_delete.heading', {
                    records: label(count),
                });
                options.submit = t('table.bulk_delete.submit', { records: label(count) });
            }
        }
        runner.run(action, url(action), trigger, options);
    };
    // A list's address may name one of the toolbar's actions, with the keys of the records that a bulk action runs on.
    // The list selects those, so that the user sees them, and may go on with them after a cancel.
    useActionLink((link) => {
        if (embeddedUrl !== undefined) return false;
        const actions = actionsOf(resource.table.toolbarActions);
        const own = actions.filter((action) => action.resourceAction);
        const bulk = actions.find((action) => action.name === link.action && !action.resourceAction);
        if (bulk && link.records.length > 0) {
            selection.selectOnly(link.records, link.versions);
            run(linkedAction(bulk), null, selection.getSnapshot());
            return true;
        }
        const action = linkedOnNone(link, own, states);
        if (action) run(action, null);
        return action !== undefined;
    });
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
        shown.page === 'all';

    // A toolbar's action is a button of the row's height, and a bulk action small text in the table's header, whose
    // confirmation is what fills the danger color.
    const actionItem = (action: Action, state: RecordActionState, bulk: boolean): ToolbarItem => ({
        key: action.name,
        control: (
            <ActionTrigger
                action={{ ...action, size: action.size ?? (bulk ? 'sm' : 'md') }}
                state={state}
                view={bulk ? 'link' : 'button'}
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

    // The actions that run on no record show when the user may run them: one that is placed there beside
    // the search, a group of them as its own menu, and the others in the toolbar's menu.
    const own = (action: Action) => (action.resourceAction && states[action.name] ? [action] : []);
    const items = resource.table.toolbarActions.flatMap((item, index): ToolbarItem[] => {
        const actions = 'group' in item ? actionsOf(item.group) : [item];
        const shown = actions.flatMap(own);
        // A group of bulk actions too gives its bulk actions to the selection bar, and its others to the toolbar.
        if (!('group' in item) || !actions.every((action) => action.resourceAction))
            return shown.filter(isPlacedOutside).map((action) => actionItem(action, states[action.name], false));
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
    const inMenu = resource.table.toolbarActions
        .flatMap((item) => {
            const actions = 'group' in item ? actionsOf(item.group) : [item];
            const isOwnMenu = 'group' in item && actions.every((action) => action.resourceAction);
            return isOwnMenu ? [] : actions.flatMap(own);
        })
        .filter((action) => !isPlacedOutside(action));
    const offered = actionsOf(resource.table.toolbarActions).filter(
        (action) => !action.resourceAction && isOfferedOnPage(builtinName(action), action.name, allowed),
    );
    // The destructive actions come last, as in a page's header.
    const bulkActions = [
        ...offered.filter((action) => !isDestructive(action)),
        ...offered.filter((action) => isDestructive(action)),
    ];
    const selectionBar = count > 0 && (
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
                offersPage && !allMatching && shown.page !== 'all'
                    ? {
                          label: t('table.selection.select_shown', { count: pageCount }),
                          onSelect: () => selection.togglePage(true),
                      }
                    : canSelectAll
                      ? {
                            label: t('table.selection.select_all', { count: total }),
                            onSelect: selection.selectAll,
                        }
                      : undefined
            }
            actions={bulkActions.map((action) => actionItem(action, selectedState(action), true))}
            onClear={onClear}
        />
    );
    return (
        <>
            {(items.length > 0 || inMenu.length > 0) && (
                <Toolbar
                    items={items}
                    menuEnd={
                        inMenu.length > 0 &&
                        inMenu.map((action) => (
                            <Fragment key={action.name}>
                                {actionItem(action, states[action.name], false).menuItem}
                            </Fragment>
                        ))
                    }
                    label={t('table.actions.label')}
                    className="min-w-8 flex-1 justify-end"
                />
            )}
            {place && selectionBar && createPortal(selectionBar, place)}
            {resourceActions.dialog}
        </>
    );
}
