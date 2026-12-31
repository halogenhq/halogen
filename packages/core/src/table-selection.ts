import type { BuiltinActionName, BulkActionNames, RecordVersions, TableQuery } from './contract.gen';
import { sameItems } from './json';

// What a list's checkboxes, its rows and its selection's bar show.
export type SelectionSnapshot = {
    // The selected rows of the pages shown since the selection began, in the order that the user selected them.
    keys: ReadonlySet<string>;
    // Those of the page's rows that may be selected.
    page: 'all' | 'some' | 'none';
    // Every record that the list's searches, filters and tab match is selected, but those deselected since.
    allMatching: boolean;
    except: string[];
};

export type SelectionOptions = {
    query: TableQuery;
    // The keys of the page's rows that may be selected, in the order they show.
    rows: string[];
    // The version that each of the page's rows showed, by its key.
    versions?: RecordVersions;
    // In place of the list's own, when what opened the table holds its choices, as a select's modal does.
    held?: HeldSelection;
};

export type HeldSelection = {
    // Those of the page's rows.
    selected: string[];
    onSelect: (keys: string[], selected: boolean) => void;
};

export type Selection = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => SelectionSnapshot;
    // What the list shows, which a renderer sets after each of its renders.
    setOptions: (options: SelectionOptions) => void;
    // With `order`, the rows as they show, every row from the one toggled last to `key`, as a shift-click does.
    toggle: (key: string, selected: boolean, order?: string[]) => void;
    // A click on a row that may not be selected does nothing.
    toggleRow: (key: string) => void;
    togglePage: (selected: boolean) => void;
    selectAll: () => void;
    // The records of `keys` in place of the others, on whatever page they are, as a link names them. `versions` takes the
    // place of those that the page showed.
    selectOnly: (keys: string[], versions: RecordVersions) => void;
    clear: () => void;
    // Leaves out a record that is gone from the list, selected or deselected. While every match is selected, one that
    // still shows, as a deleted record does beside those in the trash, stays as it is.
    drop: (key: string) => void;
    // Of the selected rows, as their pages showed them last.
    versions: () => RecordVersions;
};

// A list's selection, which a renderer creates once for the life of the list. It is kept across pages, and a new
// search, column search, filter or tab clears it, with the page that brings its records. While every matching record is
// selected, the rows of each page that comes show selected too.
export function createSelection(initial: SelectionOptions): Selection {
    const listeners = new Set<() => void>();
    let options = initial;
    let scope = scopeOf(initial.query);
    let keys: ReadonlySet<string> = new Set(initial.held?.selected);
    let allMatching = false;
    let except: string[] = [];
    let seen: RecordVersions = { ...initial.versions };
    // The row toggled last, which a range starts from.
    let anchor: string | null = null;
    let snapshot = read();

    function read(): SelectionSnapshot {
        const selected = options.rows.filter((key) => keys.has(key)).length;
        const page = selected === 0 ? 'none' : selected === options.rows.length ? 'all' : 'some';
        return { keys, page, allMatching, except };
    }

    const show = () => {
        snapshot = read();
        listeners.forEach((listener) => listener());
    };

    const reset = () => {
        keys = new Set();
        allMatching = false;
        except = [];
        anchor = null;
        seen = { ...options.versions };
    };

    const select = (changed: string[], selected: boolean) => {
        if (options.held) return options.held.onSelect(changed, selected);
        const next = new Set(keys);
        for (const key of changed) {
            if (selected) next.add(key);
            else next.delete(key);
        }
        keys = next;
        if (allMatching) except = exceptAfter(except, options.rows, keys);
        show();
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            const previous = options;
            options = next;
            if (next.versions && next.versions !== previous.versions) Object.assign(seen, next.versions);
            const shown = scopeOf(next.query);
            const sameRows = sameItems(previous.rows, next.rows);
            if (next.held) {
                if (sameRows && sameItems(previous.held?.selected ?? [], next.held.selected)) return;
                keys = new Set(next.held.selected);
            } else if (shown !== scope) {
                reset();
            } else if (sameRows) {
                return;
            } else if (allMatching) {
                keys = new Set([...keys, ...next.rows.filter((key) => !except.includes(key))]);
            }
            scope = shown;
            show();
        },
        toggle: (key, selected, order) => {
            const changed = order ? rangeKeys(order, anchor, key) : [key];
            anchor = key;
            select(changed, selected);
        },
        toggleRow: (key) => {
            if (options.rows.includes(key)) select([key], !keys.has(key));
        },
        togglePage: (selected) => select(options.rows, selected),
        selectAll: () => {
            allMatching = true;
            except = [];
            keys = new Set([...keys, ...options.rows]);
            show();
        },
        selectOnly: (chosen, versions) => {
            reset();
            keys = new Set(chosen);
            Object.assign(seen, versions);
            show();
        },
        clear: () => {
            reset();
            show();
        },
        drop: (key) => {
            if (allMatching && options.rows.includes(key)) return;
            if (!keys.has(key) && !except.includes(key)) return;
            keys = new Set([...keys].filter((each) => each !== key));
            except = except.filter((each) => each !== key);
            show();
        },
        versions: () => Object.fromEntries(Object.entries(seen).filter(([key]) => keys.has(key))),
    };
}

// How many records an action on the selection runs on. `total` is how many the list matches, when its count tells.
export function isSelecting({ keys, allMatching }: Pick<SelectionSnapshot, 'keys' | 'allMatching'>): boolean {
    return allMatching || keys.size > 0;
}

export function selectionCount({ keys, allMatching, except }: SelectionSnapshot, total: number | null): number {
    return allMatching && total !== null ? Math.max(total - except.length, 0) : keys.size;
}

// Only `target` when `anchor` is none or not shown.
function rangeKeys(order: string[], anchor: string | null, target: string): string[] {
    const from = anchor === null ? -1 : order.indexOf(anchor);
    const to = order.indexOf(target);
    if (from < 0 || to < 0) return [target];
    return order.slice(Math.min(from, to), Math.max(from, to) + 1);
}

// A row of the page that is deselected joins the exceptions, and one selected again leaves them.
function exceptAfter(except: string[], rows: string[], keys: ReadonlySet<string>): string[] {
    const left = new Set(except);
    for (const key of rows) {
        if (keys.has(key)) left.delete(key);
        else left.add(key);
    }
    return [...left];
}

function scopeOf({ search, searchColumns, filters, tab }: TableQuery): string {
    return JSON.stringify([search, searchColumns, filters, tab]);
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

// Whether the user typed the count, with or without its separators, such as "1,204" or "1.204" for 1204.
export function isTypedCount(typed: string, count: number, locale: string): boolean {
    const digits = typed.replace(/[\s.,'’٬]/gu, '');
    return digits === String(count) || digits === new Intl.NumberFormat(locale, { useGrouping: false }).format(count);
}
