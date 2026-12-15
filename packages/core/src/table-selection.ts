import type { BuiltinActionName, BulkActionNames } from './contract.gen';

// `all` covers every record that the list's search, filters and tab match, but those deselected since.
export type TableSelection = { keys: string[] } | { all: true; except: string[] };

// In the order that the list shows. Only `target` when `anchor` is none or not shown.
export function rangeKeys(keys: string[], anchor: string | null, target: string): string[] {
    const from = anchor === null ? -1 : keys.indexOf(anchor);
    const to = keys.indexOf(target);
    if (from < 0 || to < 0) return [target];
    return keys.slice(Math.min(from, to), Math.max(from, to) + 1);
}

// `keys` are the page's rows: one deselected joins the exceptions, and one selected again leaves them.
export function exceptAfter(except: string[], keys: string[], selected: Record<string, boolean>): string[] {
    const left = new Set(except);
    for (const key of keys) {
        if (selected[key]) left.delete(key);
        else left.add(key);
    }
    return [...left];
}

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
