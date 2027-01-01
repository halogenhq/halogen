import type { TreePlace } from './tree-rows';
import { actionsOf } from './action-run';
import { builtinName } from './builtin-actions';
import { colorClass, isColor } from './color-map';
import type {
    BulkActionNames,
    Column,
    RecordAbilities,
    RecordAbility,
    RecordActionStates,
    RecordClick,
    Records,
    RecordUrls,
    Resource,
    ResourceRecord,
    RecordActionState,
} from './contract.gen';
import { sameJson } from './json';
import { cellState, recordKey, rowTarget, type EmbeddedRows, type RowTarget } from './record';
import { isEditableColumn } from './table-columns';
import { isSafeUrl, pathOf } from './url';

export type RowRulesOptions = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls: RecordUrls;
    recordActions: RecordActionStates;
    // The list's query, which the links to its records carry.
    list?: string;
    bulkActions: BulkActionNames;
    base: string;
    panelPath: string;
    embedded?: EmbeddedRows;
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    expands: boolean;
};

export type RowRules = {
    key: (record: ResourceRecord) => string;
    allows: (record: ResourceRecord, ability: RecordAbility) => boolean;
    rowTarget: (record: ResourceRecord) => RowTarget | null;
    isSelectable: (record: ResourceRecord) => boolean;
    // Whether any of the page's records is.
    selectable: boolean;
    clicks: (record: ResourceRecord, canSelect: boolean) => boolean;
    // What a click on a row does.
    recordClick: RecordClick;
    // The action that a click runs on a relation manager's row.
    rowAction: (record: ResourceRecord) => string | null;
};

// Where each of a list's rows leads, whether its record can be selected, and whether a click on it does more than
// follow its link.
export function rowRules({
    resource,
    records,
    can,
    recordUrls,
    recordActions,
    list,
    bulkActions,
    base,
    panelPath,
    embedded,
    editInModal,
    expands,
}: RowRulesOptions): RowRules {
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
    // A record can be selected when it allows one of the table's bulk actions, or any record of a selectable table
    // whose page offers an action that reads the selection.
    const readers = actionsOf(resource.table.recordActions).filter((action) => action.selectedRecordsField);
    const readsSelection =
        resource.table.selectable === true &&
        records.data.some((record) => readers.some((action) => recordActions[key(record)]?.[action.name]));
    const isSelectable = (record: ResourceRecord) => readsSelection || Object.hasOwn(bulkActions, key(record));
    const recordClick = (embedded !== 'page' && resource.table.recordClick) || 'page';
    // The order that a list's rows pick their page in.
    const opening = recordClick === 'preview' ? ['view'] : recordClick === 'page' ? ['edit', 'view'] : [];
    const openers = opening.flatMap((name) =>
        actionsOf(resource.table.recordActions).filter((action) => builtinName(action) === name),
    );
    const rowAction = (record: ResourceRecord) => {
        if (embedded !== 'action' || (recordClick === 'page' && Object.hasOwn(recordUrls, key(record)))) return null;
        const states = recordActions[key(record)];
        return openers.find(({ name }) => states?.[name] && !states[name].disabled)?.name ?? null;
    };
    return {
        key,
        allows,
        rowTarget: (record) =>
            rowTarget({ resource, record, base, panelPath, recordUrls, can, list, editInModal, embedded }),
        recordClick,
        rowAction,
        isSelectable,
        selectable: records.data.some(isSelectable),
        clicks: (record, canSelect) =>
            (recordClick === 'select' && canSelect) ||
            (recordClick === 'expand' && expands) ||
            (recordClick === 'preview' && !embedded && allows(record, 'view')) ||
            rowAction(record) !== null,
    };
}

// A row of every column would scroll sideways on a phone, so there each record is a card, unless the table opts out,
// and a table with a columns layout lays its records out as cards at every width. A tree keeps its rows, whose indent
// shows what is under what.
export function showsCards(resource: Pick<Resource, 'table'>, narrow: boolean): boolean {
    return (
        (resource.table.columnsLayout ?? []).length > 0 ||
        (narrow && resource.table.withoutStackedOnMobile !== true && !resource.table.tree)
    );
}

export function cellUrl(record: ResourceRecord, name: string): string | undefined {
    const url = cellState(record, name)?.url;
    return url && isSafeUrl(url) ? url : undefined;
}

// Whether a cell of one line names a related record, by a link to it or a card of it.
export function leadsToRecord(record: ResourceRecord, column: Column, panelPath: string): boolean {
    const state = cellState(record, column.name);
    // By its path alone: the server that renders the page doesn't know the panel's origin.
    const isPage = !!state?.url && isSafeUrl(state.url) && pathOf(state.url).startsWith(`${panelPath}/`);
    if (!state?.peek && !isPage) return false;
    return !['wrap', 'list', 'bulleted', 'html'].some((name) => (column as Record<string, unknown>)[name] === true);
}

// A cell with a button of its own can't hold a link, nor can rendered HTML, whose own links a link can't hold.
function isLinkable(column: Column): boolean {
    return (
        !('copyable' in column && column.copyable === true) &&
        !('tooltip' in column && column.tooltip) &&
        !('html' in column && column.html === true) &&
        !('phone' in column && column.phone) &&
        !('action' in column && column.action) &&
        !('openable' in column && column.openable === true) &&
        !isWithoutClick(column) &&
        !isEditableColumn(column)
    );
}

export function isWithoutClick(column: Column): boolean {
    return 'withoutClick' in column && column.withoutClick === true;
}

// Best first, so that a screen reader names each row's one link after its record.
export function rowLinkColumns(columns: Column[], titleAttribute: string | null | undefined): string[] {
    const linkable = columns.filter(isLinkable);
    const everywhere = linkable.filter((column) => !column.visibleFrom);
    const rank = (column: Column) => (column.name === titleAttribute ? 0 : column.component === 'TextColumn' ? 1 : 2);
    return [
        ...[...everywhere].sort((a, b) => rank(a) - rank(b)),
        ...linkable.filter((column) => column.visibleFrom),
    ].map((column) => column.name);
}

// A cell's own URL takes the place of the row's link in it, so the row's link moves to the next column, where a click
// elsewhere in the row still finds it.
export function recordLinkColumn(candidates: string[], record: ResourceRecord): string | undefined {
    return candidates.find((name) => !cellUrl(record, name));
}

const CONTROLS = 'a[href], button, input, select, textarea, label, [role=button], [role=checkbox], [tabindex]';

// A table's row takes the clicks of its columns' cells, and a card, which has no other cells, those of its blank space
// too. A renderer may bubble the clicks of a menu or a dialog opened from either to it, from outside it.
export function isRowClick(row: HTMLElement, { type, target }: { type: string; target: EventTarget | null }): boolean {
    const pressed = target as Element;
    if (!row.contains(pressed)) return false;
    const cell = pressed.closest('[data-column]') ?? (row.matches('tr') ? null : row);
    const control = pressed.closest(CONTROLS);
    if (!cell || !row.contains(cell) || (control && cell.contains(control))) return false;
    if (pressed.closest('[data-without-click]')) return false;
    return type === 'mousedown' || document.getSelection()?.isCollapsed !== false;
}

// The whole row is a pointer's target while assistive technology lists one link (Inclusive Components' redundant
// click): the press prefetches, and the release follows an Inertia link, as Inertia's `prefetch="click"` does.
export function forwardToRowLink(row: HTMLElement, event: MouseEvent): void {
    const link = isRowClick(row, event) ? row.querySelector<HTMLAnchorElement>('a[data-row-link]') : null;
    if (!link) return;
    // Firefox opens no tab for the click of a script.
    if (event.type === 'click' && (event.metaKey || event.ctrlKey)) window.open(link.href, '_blank', 'noopener');
    else link.dispatchEvent(new MouseEvent(event.type, event));
}

// A row's own colour, or every other row's of a striped table. A `pinned` cell draws it over its own opaque surface, as
// does a row that moves.
export function rowTint(
    record: ResourceRecord,
    index: number,
    { striped, surface = 'row' }: { striped: boolean; surface?: 'row' | 'pinned' },
): string | undefined {
    const color = record.$color;
    const isPinned = surface === 'pinned';
    if (isColor(color)) return colorClass(color, isPinned ? 'tintOver' : 'tint');
    if (!striped || index % 2 === 0) return undefined;
    return isPinned ? 'bg-linear-to-r from-muted to-muted' : 'bg-muted';
}

// What a row or a card shows of its record, as values that compare as JSON, so that a visit renders the rows it
// changed. A row that moves by its handle leads nowhere, and takes no click, edit or action.
export type RowState = {
    key: string;
    record: ResourceRecord;
    // Names the row's controls.
    title: string;
    // The record's, which its actions run under.
    url: string;
    target: RowTarget | null;
    actions: Record<string, RecordActionState>;
    // The endpoint of the row's action that runs.
    running: string | null;
    canSelect: boolean;
    canUpdate: boolean;
    // Whether a click does more than follow the row's link.
    clicks: boolean;
    // The action that a click runs, in a relation manager.
    opens: string | null;
    expands: boolean;
    expanded: boolean;
    // Where the row stands in a table that shows as a tree.
    tree: TreePlace | null;
};

export function sameRow(a: RowState, b: RowState): boolean {
    return (Object.keys(b) as (keyof RowState)[]).every((name) => sameJson(a[name], b[name]));
}

// Whether a click or a key checks a row with Shift held, which selects every row up to it.
export function isShiftEvent(event: Event | undefined): boolean {
    return event instanceof MouseEvent || event instanceof KeyboardEvent ? event.shiftKey : false;
}
