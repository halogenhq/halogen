import type { BuiltinActionName, BulkActionNames } from './contract.gen';

/**
 * What a bulk action runs on, as its run sends it: the selected records' route keys, or every record that the list's
 * search, filters and tab match but those deselected since.
 */
export type TableSelection = { keys: string[] } | { all: true; except: string[] };

/**
 * The keys of the rows from `anchor` to `target`, both included, in the order the list shows `keys`: the rows that a
 * shift-click on `target` selects or deselects after a click on `anchor`. Only `target` when `anchor` is none or no
 * longer shown.
 */
export function rangeKeys(keys: string[], anchor: string | null, target: string): string[] {
    const from = anchor === null ? -1 : keys.indexOf(anchor);
    const to = keys.indexOf(target);
    if (from < 0 || to < 0) return [target];
    return keys.slice(Math.min(from, to), Math.max(from, to) + 1);
}

/**
 * The records that a selection of every matching record leaves out, once the rows of the page, `keys`, take the
 * states of `selected`: a row deselected joins them, and a row selected again leaves them.
 */
export function exceptAfter(except: string[], keys: string[], selected: Record<string, boolean>): string[] {
    const left = new Set(except);
    for (const key of keys) {
        if (selected[key]) left.delete(key);
        else left.add(key);
    }
    return [...left];
}

/**
 * How many records the selection holds: those of `total` that a selection of every matching record doesn't leave
 * out, or the rows selected one by one, `selected`.
 */
export function selectionCount(selection: TableSelection, total: number | null, selected: number): number {
    if ('keys' in selection) return selected;
    return total === null ? selected : Math.max(total - selection.except.length, 0);
}

// As Filament hides them by the trash's filter, the built-in restore and delete for good show while a record of the page
// is in the trash, and the delete while one isn't: the server's allowances for each record tell which. A page that
// lists none can't tell, and the server skips a record that an action can't run on either way.
export function isOfferedOnPage(
    builtin: BuiltinActionName | undefined,
    name: string,
    allowed: BulkActionNames,
): boolean {
    if (builtin !== 'restore' && builtin !== 'force-delete' && builtin !== 'delete') return true;
    const pages = Object.values(allowed);
    return pages.length === 0 || pages.some((names) => names.includes(name));
}
