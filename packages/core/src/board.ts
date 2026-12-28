/** @module @internal */

// `@halogenhq/core/board`: a list's board, whose cards the user moves between columns, on UI SDK's `createTransfer`. Only
// the board's chunk imports it.

import {
    createChange,
    createFocusRecovery,
    createRovingFocus,
    createTransfer,
    definePrimitive,
    elements,
    transferMessage,
    type RovingFocusMoveContext,
    type TransferDraft,
    type TransferLists,
    type TransferMessage,
} from '@ui-sdk/core';
import type {
    Board,
    BoardColumn,
    BoardColumnRecords,
    Filter,
    FilterValue,
    Flash,
    ResourceRecord,
} from './contract.gen';
import { EMPTY_OPTION } from './filters';
import { guardDrag } from './drag-guard';
import type { MessageKey, Translator } from './i18n';
import { CARD_KEYS, recordKeydown } from './rows';

// A card's move: the keys of the columns it left and entered, and its place in the last.
export type BoardMove = { key: string; from: string; to: string; index: number; value: TransferLists };

export type BoardOptions = {
    // Each column's cards by the column's key, in order.
    value?: TransferLists;
    // Runs once per move, as the card drops.
    onMove?: (move: BoardMove) => void;
    // Whether the cards of one column change places. A card that stays in its column goes back to its place otherwise.
    ordered?: boolean;
    message?: (message: TransferMessage) => string;
    // Selects or deselects the card, when it can be selected.
    onCardToggle?: (key: string) => void;
};

// `unloaded` is how many of the column's records the board doesn't hold, which its messages count.
type ColumnProps = { value: string; label?: string; unloaded?: number };
// A `fixed` card keeps to its column, where it may still change its place.
// `column` and `index` say where a card stood once it leaves with the focus.
type ItemProps = {
    value: string;
    label?: string;
    disabled?: boolean;
    fixed?: boolean;
    column?: string;
    index?: number;
};

type BoardState = { value: TransferLists; moving: TransferDraft | null; focused: string | null };

const isDragging = ({ moving }: BoardState) => !!moving?.pointer && moving.keys.length > 0;

const PLACES = new Set(['ArrowUp', 'ArrowDown', 'Home', 'End']);

const ARROWS = `${CARD_KEYS.previous} ${CARD_KEYS.next} ${CARD_KEYS.left} ${CARD_KEYS.right}`;

// Up, Down, Home and End stay in the card's column. Left and Right go to the next column that has a card, to the one
// nearest on screen, as each column scrolls by itself.
function besideCard(event: KeyboardEvent, { from, items, rtl }: RovingFocusMoveContext<ItemProps>): string | undefined {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    const own = items.filter(({ props }) => props.column === from.props.column);
    const at = own.findIndex(({ key }) => key === from.key);
    if (event.key === 'ArrowUp') return own[Math.max(0, at - 1)].key;
    if (event.key === 'ArrowDown') return own[Math.min(own.length - 1, at + 1)].key;
    if (event.key === 'Home') return own[0].key;
    if (event.key === 'End') return own.at(-1)!.key;
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    const columns = [...new Set(items.map(({ props }) => props.column))];
    const step = (event.key === 'ArrowRight') === rtl ? -1 : 1;
    const column = columns[columns.indexOf(from.props.column) + step];
    if (column === undefined) return from.key;
    const { top } = from.el.getBoundingClientRect();
    const distance = (el: HTMLElement) => Math.abs(el.getBoundingClientRect().top - top);
    return items
        .filter(({ props }) => props.column === column)
        .reduce((nearest, item) => (distance(item.el) < distance(nearest.el) ? item : nearest)).key;
}

const FOCUSABLE =
    'a[href], button, input, select, textarea, summary, [contenteditable]:not([contenteditable=false]), [tabindex]';

// Takes the controls of a card out of the tab order until `release`. A host draws some of them, and any may come late,
// so they are read from the page.
function holdControls(card: HTMLElement): () => void {
    const held = new Map<HTMLElement, string | null>();
    const hold = () => {
        for (const control of card.querySelectorAll<HTMLElement>(FOCUSABLE)) {
            if (control.tabIndex < 0) continue;
            held.set(control, control.getAttribute('tabindex'));
            control.tabIndex = -1;
        }
    };
    hold();
    const changes = new MutationObserver(hold);
    changes.observe(card, { childList: true, subtree: true, attributeFilter: ['tabindex', 'href', 'contenteditable'] });
    return () => {
        changes.disconnect();
        for (const [control, tabindex] of held) {
            if (tabindex === null) control.removeAttribute('tabindex');
            else control.setAttribute('tabindex', tabindex);
        }
    };
}

// The cards are one tab stop, the card that last held the focus, and Tab goes on to that card's own controls. Each column
// is a grid with a row for each card, since a card holds links and a menu, which an option of a listbox can't, and a
// screen reader hands the arrows to a grid, which it keeps for itself in a list.
//
// A mouse drags the whole card. A finger scrolls the column with it, so it drags the handle, which also takes the keys. A
// renderer gives the handle `touch-action: none`.
export const board = definePrimitive({
    name: 'board',
    options: { value: 'value', onMove: 'callback', ordered: 'boolean', message: 'value', onCardToggle: 'callback' },
    controlled: ['value'],
    state: (options: BoardOptions): BoardState => ({ value: options.value ?? {}, moving: null, focused: null }),
    sync: (options) => (options.value === undefined ? {} : { value: options.value }),
    api: (context) => {
        const change = createChange(context);
        const item = (key: string) =>
            elements<ItemProps>(context, 'item').find(({ props }) => props.value === key)?.props;
        const column = (key: string) =>
            elements<ColumnProps>(context, 'column').find(({ props }) => props.value === key)?.props;
        const roving = createRovingFocus<BoardState, ItemProps>(context, {
            slot: 'item',
            key: 'focused',
            move: besideCard,
        });
        return {
            roving,
            keydown: (event: KeyboardEvent, card: HTMLElement, key: string) => {
                if (recordKeydown(event, card, ARROWS, () => context.options().onCardToggle?.(key)))
                    roving.keydown(event, card);
            },
            // Holds the controls of a card while another has the tab stop.
            bindControls: (card: HTMLElement, key: string) => {
                let release: (() => void) | undefined;
                const follow = () => {
                    if (context.store.get().focused !== key) {
                        release ??= holdControls(card);
                        return;
                    }
                    release?.();
                    release = undefined;
                };
                follow();
                const unsubscribe = context.store.subscribe(follow);
                return () => {
                    unsubscribe();
                    release?.();
                };
            },
            // A card that leaves the board hands the focus to the one that takes its place, or to the last of its column.
            // One that only moves keeps it.
            recovery: createFocusRecovery<ItemProps>({
                fallback: ({ key, props }) => {
                    if (roving.items().some((item) => item.key === key)) return;
                    const left = roving.items().filter((item) => item.props.column === props.column);
                    return (left.find((item) => (item.props.index ?? 0) >= (props.index ?? 0)) ?? left.at(-1))?.el;
                },
            }),
            // A key for a place that the board wouldn't keep.
            isIdle: (key: string) =>
                !context.options().ordered && context.store.get().moving !== null && PLACES.has(key),
            transfer: createTransfer<BoardState>(context, {
                key: 'value',
                draft: 'moving',
                set: (value, details) => {
                    const { key, from, to, index } = details;
                    if (from === to && !context.options().ordered) return false;
                    context.options().onMove?.({ key, from, to, index, value });
                    return change('value', value, details);
                },
                accepts: (key) => item(key)?.fixed !== true,
                disabled: (key) => item(key)?.disabled === true,
                label: (key) => item(key)?.label,
                message: ({ list, total, ...rest }) => {
                    const { label = list, unloaded = 0 } = column(list) ?? {};
                    const message = { ...rest, list: label, total: total + unloaded };
                    return context.options().message?.(message) ?? transferMessage(message);
                },
            }),
        };
    },
    slots: (slot) => ({
        root: slot<{}, { lists: TransferLists }>({
            keys: { none: 'Each card takes the keys that move along the cards.' },
            state: (state, { api }) => ({ lists: api.transfer.lists(state) }),
        }),
        column: slot<ColumnProps>({
            role: 'grid',
            props: { value: 'string', label: 'string', unloaded: 'number' },
            keys: { none: 'Each card takes the keys that move along the cards.' },
            attrs: (state, { api, key }) => ({
                'data-over': state.moving?.keys.some((moving) => api.transfer.lists(state)[key]?.includes(moving))
                    ? ''
                    : undefined,
            }),
            bind: (el, { api, key }) => api.transfer.bindList(el, key),
        }),
        item: slot<ItemProps>({
            role: 'row',
            focus: 'roving',
            props: {
                value: 'string',
                label: 'string',
                disabled: 'boolean',
                fixed: 'boolean',
                column: 'string',
                index: 'number',
            },
            attrs: (state, part) => ({
                tabindex: part.api.roving.tabIndex(state, part),
                'data-dragging': part.api.transfer.dragging(state, part.key) ? '' : undefined,
                'data-moving': part.api.transfer.moving(state, part.key) ? '' : undefined,
            }),
            on: {
                // The handle stops the keys of a card that is picked up.
                keydown: (event, { el, api, key }) => {
                    if (el) api.keydown(event as KeyboardEvent, el, key);
                },
                // A card takes the tab stop once anything in it has the focus, such as its menu after a click.
                focusin: (_event, { api, key }) => api.roving.remember(key),
                pointerdown: (event, { api, key, store }) => {
                    const press = event as PointerEvent;
                    if (press.pointerType !== 'mouse' || (press.target as Element).closest(CONTROLS)) return;
                    guardDrag(press, store, isDragging);
                    api.transfer.pointerdown(press, key);
                },
                // A link in the card would drag its address in place of the card.
                dragstart: (event) => event.preventDefault(),
            },
            bind: (el, part) => {
                const cleanups = [
                    part.api.transfer.bindItem(el, part.key),
                    part.api.roving.bind(el, part),
                    part.api.recovery.bind(el, part),
                    part.api.bindControls(el, part.key),
                ];
                return () => cleanups.forEach((cleanup) => cleanup());
            },
        }),
        handle: slot<{ value: string }>({
            role: 'button',
            focus: 'native',
            press: { none: "createTransfer's keydown picks the card up and drops it on Space and Enter." },
            props: { value: 'string' },
            attrs: (state, { api, key }) => ({
                type: 'button',
                'aria-pressed': String(api.transfer.moving(state, key)),
            }),
            on: {
                keydown: (event, { api, key }) => {
                    const press = event as KeyboardEvent;
                    if (api.isIdle(press.key)) press.preventDefault();
                    else if (!api.transfer.keydown(press, key)) return;
                    event.stopPropagation();
                },
                pointerdown: (event, { api, key, store }) => {
                    guardDrag(event as PointerEvent, store, isDragging);
                    api.transfer.pointerdown(event as PointerEvent, key);
                },
            },
        }),
    }),
    agent: { actions: [] },
});

// A press on one of them is its own.
const CONTROLS = 'button, input, select, textarea, label, [role=button], [role=checkbox], [contenteditable]';

const MESSAGES: Record<TransferMessage['type'], MessageKey> = {
    grab: 'table.board.grab',
    move: 'table.board.move',
    drop: 'table.board.drop',
    cancel: 'table.board.cancel',
};

const UNORDERED_MESSAGES: Record<TransferMessage['type'], MessageKey> = {
    grab: 'table.board.grab_unordered',
    move: 'table.board.move_unordered',
    drop: 'table.board.drop_unordered',
    cancel: 'table.board.cancel_unordered',
};

// The table's sort places the cards of a board that isn't `ordered`, so its messages name no position.
export function boardMessage(t: Translator, ordered: boolean): (message: TransferMessage) => string {
    const messages = ordered ? MESSAGES : UNORDERED_MESSAGES;
    return ({ type, label, list, position, total }) => t(messages[type], { label, column: list, position, total });
}

// A column of the board as the list shows it. `key` is its value, or empty for the records without one, as the query's
// `limits[key]` names it.
export type BoardLane = Pick<BoardColumn, 'color' | 'icon'> & {
    key: string;
    value: string | null;
    // None for the records without a value.
    label: string | null;
    total: number;
};

export function boardLanes(board: Board, columns: BoardColumnRecords[]): BoardLane[] {
    return columns.map(({ value, label, total }) => {
        const declared = board.columns?.find((column) => column.value === value);
        return {
            key: value ?? '',
            value,
            label: label ?? declared?.label ?? value,
            color: declared?.color,
            icon: declared?.icon,
            total,
        };
    });
}

// The columns that the list's own filter of the board's column leaves in, since the others hold nothing that it shows.
export function filteredLanes(
    lanes: BoardLane[],
    board: Board,
    filters: Filter[],
    values: Record<string, FilterValue>,
): BoardLane[] {
    const filter = filters.find(({ name, component }) => name === board.column && component === 'SelectFilter');
    const value = filter && values[filter.name];
    const kept = typeof value === 'string' ? [value] : Array.isArray(value) ? value : [];
    const left = lanes.filter(({ key }) => kept.includes(key || EMPTY_OPTION));
    return left.length > 0 ? left : lanes;
}

export function laneOf(board: Board, record: ResourceRecord): string {
    const value = record[board.column];
    return value === null || value === undefined ? '' : String(value);
}

type ListProps = { records: { data: ResourceRecord[] }; boardColumns?: BoardColumnRecords[] | null };

// The list's props with `move` made, before the server answers: the card in its place, and one more record in the column
// it enters.
export function withMovedCard<P extends ListProps>(props: P, board: Board, keyName: string, move: BoardMove): P {
    const moved = props.records.data.find((record) => String(record[keyName]) === move.key);
    if (!moved) return props;
    const count = (key: string) => (key === move.to ? 1 : 0) - (key === move.from ? 1 : 0);
    const data = props.records.data.filter((record) => record !== moved);
    data.splice(placeIn(data, keyName, move), 0, { ...moved, [board.column]: move.to === '' ? null : move.to });
    return {
        ...props,
        records: { ...props.records, data },
        boardColumns: props.boardColumns?.map((column) => ({
            ...column,
            total: column.total + count(column.value ?? ''),
        })),
    };
}

// Whether the list, as the server sent it after `move`, leaves the card out. A column with more records than the page
// holds may have it further down, so that says no.
export function leavesList({ records, boardColumns }: ListProps, board: Board, keyName: string, move: BoardMove) {
    const column = boardColumns?.find(({ value }) => (value ?? '') === move.to);
    const cards = records.data.filter((record) => laneOf(board, record) === move.to);
    return !!column && cards.length >= column.total && !cards.some((record) => String(record[keyName]) === move.key);
}

// Every record's key once `move` changed places in its column: beside the card that it dropped next to.
export function movedOrder(records: ResourceRecord[], keyName: string, move: BoardMove): string[] {
    const data = records.filter((record) => String(record[keyName]) !== move.key);
    const keys = data.map((record) => String(record[keyName]));
    keys.splice(placeIn(data, keyName, move), 0, move.key);
    return keys;
}

function placeIn(data: ResourceRecord[], keyName: string, { value, to, index }: BoardMove): number {
    const at = (key: string | undefined) => data.findIndex((record) => String(record[keyName]) === key);
    const next = at(value[to][index + 1]);
    return next >= 0 ? next : at(value[to][index - 1]) + 1 || data.length;
}

// The save's own toast says it in place of the record's name. One in the host's words stays as it is, beside another.
export function tellLeft(flash: Flash, label: string, body: string) {
    const toasts = flash.toasts ?? [];
    if (toasts.some(({ status }) => status === 'danger')) return;
    const own = toasts.find((toast) => toast.body === label);
    flash.toasts = own
        ? toasts.map((toast) => (toast === own ? { ...own, body } : toast))
        : [...toasts, { status: 'info', title: body }];
}
