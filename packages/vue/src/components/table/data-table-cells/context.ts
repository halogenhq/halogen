import {
    sameJson,
    type ActionGroup,
    type Infolist,
    type RecordActionState,
    type ResourceRecord,
} from '@halogenhq/core';
import type { RowSlots } from '@halogenhq/core/action-items';
import { isRowClick, type CellEdit, type RowTarget, type Selection, type TreePlace } from '@halogenhq/core/table';
import { inject, type Component, type InjectionKey } from 'vue';
import type { RecordRunProps } from '@/components/actions/record-actions';

// The cells of a list's rows and cards: a schema column's, which holds its row's link, the selection's checkboxes and
// the row's actions, which read their record through `ROW` and what the rows share through `ROWS`.

// What a row or a card shows of its record, as values that compare as JSON, so that a visit draws the rows it changed.
// A row that moves by its handle leads nowhere, and takes no click, edit or action.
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
    expanded: boolean;
    // Where the row stands in a table that shows as a tree.
    tree: TreePlace | null;
};
export const ROW: InjectionKey<() => RowState> = Symbol('row');

export function sameRow(a: RowState, b: RowState) {
    return (Object.keys(b) as (keyof RowState)[]).every((name) => sameJson(a[name], b[name]));
}

type ColumnAction = { label: string; run: (trigger: HTMLElement) => void };

// What every row shares. A component that reads one of these draws again as that one changes alone.
export type RowsContext = {
    selection: Selection;
    readonly selected: ReturnType<Selection['getSnapshot']>;
    // With `range`, the rows from the one clicked last to `key`, as a shift-click selects them.
    selectRow: (key: string, selected: boolean, range: boolean) => void;
    readonly choosesOne: boolean;
    // Best first (core's `tableColumns`).
    readonly linkColumns: string[];
    readonly title: string | undefined;
    // The column whose cell carries the tree's levels, and what opens and closes a branch. `focusable` while the rows
    // move, which take no focus themselves.
    readonly tree: {
        column: string | undefined;
        toggle: (key: string, open: boolean) => void;
        focusable: boolean;
    } | null;
    // In a modal that chooses a record, a link would leave the form that the modal fills.
    readonly withoutLinks: boolean;
    // What a row's actions run with, whose place on the row the slots say, and which of those any row of the page fills.
    actionsOf: (row: RowState) => RecordRunProps;
    readonly slots: RowSlots;
    readonly reserved: { primary: boolean; menu: boolean };
    // Whether the host's render hooks put anything beside the rows' actions.
    readonly hasHooks: boolean;
    // The menus that the rows' actions open.
    readonly menus: ActionGroup[];
    readonly panelPath: string;
    // A card's links take the focus themselves, since a card has no row to take it.
    readonly focusableLinks: boolean;
    // `null` where the user may not change the record.
    edit: (row: RowState, column: string) => CellEdit | null;
    columnAction: (row: RowState, name: string) => ColumnAction | null;
    readonly expands: boolean;
    readonly infolist: Infolist | undefined;
    // The list's address, under which a record's `expansion` answers.
    readonly listBase: string;
    expansionId: (key: string) => string;
    toggleExpanded: (key: string) => void;
    drawExpansion?: (scope: { record: ResourceRecord }) => unknown;
    // Behind the whole row, or over the opaque surface that a pinned cell or a row that moves has of its own.
    tint: (record: ResourceRecord, index: number, surface?: 'row' | 'pinned') => string | undefined;
    // As the table's `recordClick` says: it follows the row's link by default.
    click: (event: MouseEvent, row: RowState) => void;
};
export const ROWS: InjectionKey<RowsContext> = Symbol('rows');

// The menu that moves a row in place of its actions, from the chunk of the rows that move.
export const ROW_MOVES: InjectionKey<Component<{ row: RowState }>> = Symbol('row-moves');

export const useRows = () => inject(ROWS)!;
export const useRow = () => inject(ROW)!;

// The whole row is a pointer's target while assistive technology lists one link (Inclusive Components' redundant
// click): the press prefetches, and the release follows an Inertia link, as Inertia's `prefetch="click"` does.
export function forwardToRowLink(event: MouseEvent) {
    const row = event.currentTarget as HTMLElement;
    if (!isRowClick(row, event)) return;
    row.querySelector('a[data-row-link]')?.dispatchEvent(new MouseEvent(event.type, event));
}
