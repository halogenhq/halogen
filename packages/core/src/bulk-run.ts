import { actionsOf, type RunOptions } from './action-run';
import { isDestructive } from './action-slots';
import { actionLabel } from './action-words';
import { builtinLabel, builtinName } from './builtin-actions';
import { bulkSelection, isInSelection } from './bulk-actions';
import type { Action, BulkActionNames, RecordActionState, Records, Resource } from './contract.gen';
import type { Translator } from './i18n';
import { optimisticRows } from './optimistic-rows';
import { recordsTotal } from './table-pagination';
import { isOfferedOnPage, selectionCount, type Selection, type SelectionSnapshot } from './table-selection';

type Labels = Pick<Resource, 'modelLabel' | 'pluralModelLabel'>;

// Such as "3 posts". The model's labels are its singular and its plural, so a locale's other plural forms take the
// plural.
function recordsLabel({ modelLabel, pluralModelLabel }: Labels, count: number, t: Translator, locale: string): string {
    const isOne = new Intl.PluralRules(locale).select(count) === 'one';
    return t('table.records', { count, label: isOne ? modelLabel : pluralModelLabel });
}

export type BulkRunOptions = {
    selection: Selection;
    resource: Resource;
    // How many records match, where the server counted them.
    total: number | null;
    // By the record's route key.
    allowed: BulkActionNames;
    // The page prop of a table that another page embeds, such as a relation manager's, whose rows show an optimistic
    // action's outcome. A list's rows are the page's own `records`.
    tableProp: string | undefined;
    t: Translator;
    locale: string;
    // Once the action's success has cleared the selection.
    onDeselected: () => void;
};

// How the bulk `action` runs on the records `chosen`.
export function bulkRun(
    action: Action,
    chosen: SelectionSnapshot,
    { selection, resource, total, allowed, tableProp, t, locale, onDeselected }: BulkRunOptions,
): RunOptions {
    const count = selectionCount(chosen, total);
    const records = recordsLabel(resource, count, t, locale);
    const options: RunOptions = {
        selection: bulkSelection(chosen, action.requiresVersion ? selection.versions() : undefined),
        // A modal without a heading of its own names what the action runs on, and the built-in delete what goes.
        heading: t('actions.modal.heading_records', { label: actionLabel(action, t, true), records }),
        onSuccess: () => {
            if (!action.deselectRecordsAfterCompletion) return;
            selection.clear();
            onDeselected();
        },
    };
    if (action.optimistic) {
        options.optimistic = optimisticRows(
            resource,
            (key) => isInSelection(chosen, key) && (allowed[key]?.includes(action.name) ?? false),
            action.optimistic,
            tableProp,
        );
    }
    const builtin = builtinName(action);
    if (builtin === 'delete' || builtin === 'force-delete') {
        options.description = t('table.bulk_delete.description', { label: resource.pluralModelLabel });
        // A delete that the trash can undo asks for no confirmation.
        if (chosen.allMatching && action.requiresConfirmation) options.countToType = count;
        if (builtin === 'delete' && builtinLabel(action, t) !== undefined) {
            options.heading = t('table.bulk_delete.heading', { records });
            options.submit = t('table.bulk_delete.submit', { records });
        }
    }
    return options;
}

// What the export's dialog takes for the bulk export: the selection, or every matching record.
export function bulkExport(action: Action, chosen: SelectionSnapshot, total: number | null) {
    const count = selectionCount(chosen, total);
    return chosen.allMatching ? { action, except: chosen.except, count } : { action, keys: [...chosen.keys], count };
}

// The bulk actions that the page's records offer. The destructive ones come last, as in a page's header.
export function offeredBulkActions({ table }: Resource, allowed: BulkActionNames): Action[] {
    const offered = actionsOf(table.toolbarActions).filter(
        (action) => !action.resourceAction && isOfferedOnPage(builtinName(action), action.name, allowed),
    );
    return [...offered.filter((action) => !isDestructive(action)), ...offered.filter(isDestructive)];
}

// The contract's limit of a run on the queue, which the table's own doesn't change.
const MAX_QUEUED_RECORDS = 100_000;

const NO_STATE: RecordActionState = {};

// Of the selected records that the bulk `action` runs on. An export streams as many as match.
function limitOf(action: Action, { table }: Resource): number {
    if (builtinName(action) === 'export') return Infinity;
    return action.queued ? MAX_QUEUED_RECORDS : table.maxSelectableRecords;
}

// Why the bulk `action` can't run on the records `shown`: one that requires versions runs only on rows that a page
// showed, and any other on as many as its limit.
export function bulkActionState(
    action: Action,
    shown: SelectionSnapshot,
    { resource, total, t }: { resource: Resource; total: number | null; t: Translator },
): RecordActionState {
    if (shown.allMatching && action.requiresVersion) {
        return { disabled: true, tooltip: t('table.selection.rows_only') };
    }
    const limit = limitOf(action, resource);
    if (selectionCount(shown, total) <= limit) return NO_STATE;
    return { disabled: true, tooltip: t('table.selection.over_limit', { count: limit }) };
}

export type SelectionWords = {
    count: string;
    // What the bar offers to select beyond the selection, if anything.
    selectAll?: { label: string; onSelect: () => void };
};

// What the selection's bar says. `offersPage` where no checkbox selects the page's records.
export function selectionWords(
    selection: Selection,
    shown: SelectionSnapshot,
    {
        resource,
        records,
        actions,
        offersPage,
        t,
        locale,
    }: {
        resource: Resource;
        records: Records;
        // The bar's (`offeredBulkActions`).
        actions: Action[];
        offersPage?: boolean;
        t: Translator;
        locale: string;
    },
): SelectionWords {
    const { allMatching, except, page } = shown;
    const total = recordsTotal(records, resource.table.countLimit);
    const count = selectionCount(shown, total);
    const label = (count: number) => recordsLabel(resource, count, t, locale);
    if (allMatching) {
        return {
            count:
                except.length && total !== null
                    ? t('table.selection.all_matching_except', { count, records: label(total) })
                    : t('table.selection.all_matching', { records: label(count) }),
        };
    }
    const words = { count: t('table.selection.count', { count }) };
    const pageCount = records.data.length;
    if (page !== 'all') {
        if (!offersPage) return words;
        const onSelect = () => selection.togglePage(true);
        return { ...words, selectAll: { label: t('table.selection.select_shown', { count: pageCount }), onSelect } };
    }
    // The bar offers every matching record only when one of its actions may run on that many.
    const { selectCurrentPageOnly, maxSelectableRecords } = resource.table;
    const queued = actions.filter((action) => action.queued && !action.requiresVersion);
    const limit = Math.max(maxSelectableRecords, ...queued.map((action) => limitOf(action, resource)));
    if (selectCurrentPageOnly || total === null || total <= pageCount || total > limit) return words;
    const onSelect = selection.selectAll;
    return { ...words, selectAll: { label: t('table.selection.select_all', { count: total }), onSelect } };
}
