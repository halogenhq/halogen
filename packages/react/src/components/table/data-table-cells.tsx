import {
    cellState,
    isColor,
    type ActionGroup,
    type Alignment,
    type Color,
    type Column,
    type RecordActionState,
    type ResourceRecord,
    isPanelUrl,
    isSafeUrl,
    pathOf,
    sameJson,
} from '@halogenhq/core';
import { isEditableColumn, type RowTarget, type Selection } from '@halogenhq/core/table';
import { config, Link } from '@inertiajs/react';
import { CheckboxIndicator, Checkbox as CheckboxRoot } from '@ui-sdk/react/checkbox';
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, CheckIcon, MinusIcon } from 'lucide-react';
import { createContext, use, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import type { MenuTarget } from '@/components/actions/action-group-menu';
import type { SelectedRecords } from '@/components/actions/record-actions';
import type { CellEdit } from '@/components/columns/cell-write';
import { ColumnCell } from '@/components/columns/column-cell';
import { Checkbox } from '@/components/ui/checkbox';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The cells of a list's rows and cards: a schema column's, which holds its row's link, the selection's checkboxes and
// the row's actions, which read their record through `RowContext` and what the rows share through `RowsContext`.

export const SELECT = 'select';
export const EXPAND = 'expand';
export const ACTIONS = 'actions';
// In pixels, where a pinned column after it starts.
export const SELECT_WIDTH = 40;

const TITLE_ALIGNMENTS: Record<Alignment, string> = {
    start: '-mx-1',
    center: 'mx-auto',
    end: 'ms-auto -me-1',
};

// What a row or a card shows of its record, as values that compare as JSON, so that a visit renders the rows it
// changed. A row that moves by its handle leads nowhere, and takes no click, edit or action.
// A cell's room at its sides. At the card's edges it is the card's own.
export const CELL =
    'px-(--cell-padding) first:ps-(--select-padding,var(--cell-padding)) has-[[data-cell-description]]:py-2.5';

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
    expanded: boolean;
};
export const RowContext = createContext<RowState | null>(null);

export function sameRow(a: RowState, b: RowState) {
    return (Object.keys(b) as (keyof RowState)[]).every((name) => sameJson(a[name], b[name]));
}

type ColumnAction = { label: string; run: (trigger: HTMLElement) => void };

// What every row shares, which stays as it is while a visit changes the records alone.
export type RowsContextValue = {
    // For what shows it to follow.
    selection: Selection;
    // With `range`, the rows from the one clicked last to `key`, as a shift-click selects them.
    selectRow: (key: string, selected: boolean, range: boolean) => void;
    choosesOne: boolean;
    // Best first (see `rowLinkColumns`).
    linkColumns: string[];
    title: string | undefined;
    // In a modal that chooses a record, a link would leave the form that the modal fills.
    withoutLinks: boolean;
    // `inline` on a card's first line, which its triggers keep to, and `primary` and `menu` where a card holds them apart.
    actions: (row: RowState, place?: 'inline' | 'primary' | 'menu') => ReactNode;
    // What the host's render hooks put beside a row's actions, for a place that holds the actions in a menu.
    hooks: (row: RowState) => ReactNode;
    // Whether any row shows the action that stands beside the menu.
    hasPrimaryAction: boolean;
    // The menus that the rows' actions open, and what each shows on a row.
    menus: ActionGroup[];
    menuItems: (row: RowState, group: ActionGroup, trigger: MenuTarget['trigger']) => ReactNode;
    panelPath: string;
    // A card's links take the focus themselves, since a card has no row to take it.
    focusableLinks: boolean;
    // `null` where the user may not change the record.
    edit: (row: RowState, column: string) => CellEdit | null;
    columnAction: (row: RowState, name: string, selected?: SelectedRecords) => ColumnAction | null;
    readsSelection: (action: string) => boolean;
    expands: boolean;
    expandToggle: (row: RowState, inline?: boolean) => ReactNode;
    expansion: (row: RowState) => ReactNode;
    // Behind the whole row, or over the opaque surface that a pinned cell or a row that moves has of its own.
    tint: (record: ResourceRecord, index: number, surface?: 'row' | 'pinned') => string | undefined;
    // As the table's `recordClick` says: it follows the row's link by default.
    click: (event: ReactMouseEvent<HTMLElement>, row: RowState) => void;
};
export const RowsContext = createContext<RowsContextValue | null>(null);

// For an action that reads the selection as it runs, and waits, disabled, for one: it renders as the selection starts
// and ends.
export function WithSelected({ children }: { children: (selected: SelectedRecords) => ReactNode }) {
    const { selection } = use(RowsContext)!;
    return (
        <WithSnapshot source={selection} select={({ keys }) => keys.size === 0}>
            {(isEmpty) => children({ isEmpty, keys: () => [...selection.getSnapshot().keys] })}
        </WithSnapshot>
    );
}

// A `card` gives its title its own room, which a table's cell takes from its column.
type DataCellProps = {
    column: Column;
    value: unknown;
    truncate?: boolean;
    card?: boolean;
    withoutDescription?: boolean;
};

export function DataCell(props: DataCellProps) {
    const rows = use(RowsContext)!;
    const row = use(RowContext)!;
    const name = 'action' in props.column && typeof props.column.action === 'string' ? props.column.action : undefined;
    if (!name) return valueCell(props, row, rows, null);
    if (!rows.readsSelection(name)) return valueCell(props, row, rows, rows.columnAction(row, name));
    return (
        <WithSelected>{(selected) => valueCell(props, row, rows, rows.columnAction(row, name, selected))}</WithSelected>
    );
}

// The row takes the focus, and Enter on it follows the link that the row's link column holds, as a click does.
function valueCell(
    { column, value, truncate, card, withoutDescription }: DataCellProps,
    row: RowState,
    rows: RowsContextValue,
    action: ColumnAction | null,
) {
    const { record, target } = row;
    const url = rows.withoutLinks ? undefined : cellUrl(record, column.name);
    const wrap = url
        ? (content: ReactNode) => (
              <CellLink url={url} newTab={'openUrlInNewTab' in column && column.openUrlInNewTab === true}>
                  {content}
              </CellLink>
          )
        : action
          ? (content: ReactNode) => (
                <button
                    type="button"
                    className="cursor-pointer rounded-sm text-start hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                    onClick={(event) => action.run(event.currentTarget)}
                >
                    {content}
                    <span className="sr-only">: {action.label}</span>
                </button>
            )
          : target && column.name === recordLinkColumn(rows.linkColumns, record)
            ? (content: ReactNode) => (
                  <RowLink target={target} panelPath={rows.panelPath} focusable={rows.focusableLinks}>
                      {content}
                  </RowLink>
              )
            : undefined;
    const editable = isEditableColumn(column);
    const title = !card && column.name === rows.title;
    const ownClick = withoutClick(column) || editable || !!url;
    const related = !card && !title && leadsToRecord(record, column, rows.panelPath);
    const cell = (
        <ColumnCell
            column={column}
            value={value}
            record={record}
            link={wrap}
            edit={editable ? rows.edit(row, column.name) : undefined}
            truncate={truncate || title || related}
            withoutDescription={withoutDescription}
        />
    );
    const kept = ownClick ? (
        <div data-without-click="" className="max-w-full min-w-0">
            {cell}
        </div>
    ) : (
        cell
    );
    // It repeats from row to row, so it leaves the room to the record's own columns. The padding holds its focus ring.
    if (related) return <div className="-m-1 p-1 group-data-fluid/cell:max-w-46">{kept}</div>;
    if (!title) return kept;
    // The title's width keeps to the side of the cell that the column aligns its content to, as its header does, and
    // its text cuts itself with an ellipsis, which a box around its lines can't draw. The padding holds the outline of a
    // link in it. Its measure is what it asks of the table, and it fills the share that the table then gives its column:
    // a percentage's minimum counts for nothing as a table sizes its columns. A table that would scroll takes the measure
    // back to its least first (`useTableFit`).
    return (
        <div
            data-title-measure=""
            className={cn(
                '-my-1 max-w-[var(--title-measure,--spacing(50))] min-w-full overflow-hidden p-1 @xl:max-w-[var(--title-measure,--spacing(72))] @3xl:max-w-[var(--title-measure,19rem)]',
                TITLE_ALIGNMENTS[column.alignment ?? 'start'],
            )}
        >
            {kept}
        </div>
    );
}

export function ActionsCell() {
    return use(RowsContext)!.actions(use(RowContext)!);
}

export function ExpandCell() {
    return use(RowsContext)!.expandToggle(use(RowContext)!);
}

// The registry's checkbox draws a partial selection as its check on no fill, which reads as a disabled checked box, so
// the page's checkbox takes UI SDK's parts in the registry's look, filled with a dash while some rows are selected.
export function SelectPageCheckbox() {
    const t = useTranslator();
    const { selection, choosesOne } = use(RowsContext)!;
    if (choosesOne) return <span className="sr-only">{t('table.selection.select_row')}</span>;
    return (
        <WithSnapshot source={selection} select={({ page }) => page}>
            {(page) => (
                <CheckboxRoot
                    data-select-page=""
                    aria-label={t('table.selection.select_page')}
                    checked={page === 'some' ? 'indeterminate' : page === 'all'}
                    onCheckedChange={(next) => selection.togglePage(next === true)}
                    className={cn(
                        'relative flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input transition-colors outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50',
                        'data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground data-indeterminate:border-primary data-indeterminate:bg-primary data-indeterminate:text-primary-foreground dark:data-checked:bg-primary dark:data-indeterminate:bg-primary',
                    )}
                >
                    <CheckboxIndicator className="grid place-content-center text-current">
                        {(state) =>
                            state.indeterminate ? (
                                <MinusIcon aria-hidden="true" className="size-3.5" />
                            ) : (
                                <CheckIcon aria-hidden="true" className="size-3.5" />
                            )
                        }
                    </CheckboxIndicator>
                </CheckboxRoot>
            )}
        </WithSnapshot>
    );
}

export function SelectRowCheckbox() {
    const t = useTranslator();
    const { selection, selectRow } = use(RowsContext)!;
    const { key, title, canSelect } = use(RowContext)!;
    if (!canSelect) return null;
    return (
        <WithSnapshot source={selection} select={({ keys }) => keys.has(key)}>
            {(checked) => (
                <Checkbox
                    aria-label={t('table.selection.select_record', { title })}
                    checked={checked}
                    onCheckedChange={(next, details) => selectRow(key, next === true, isShiftEvent(details.event))}
                />
            )}
        </WithSnapshot>
    );
}

function isShiftEvent(event: Event | undefined) {
    return event instanceof MouseEvent || event instanceof KeyboardEvent ? event.shiftKey : false;
}

// A cell grows to fit its content, so the content of a column of a fixed width, which includes the cell's padding, is cut
// at that width.
export function Fixed({ width, children }: { width: number | undefined; children: ReactNode }) {
    if (width === undefined) return children;
    return (
        <div className="truncate" style={{ maxWidth: `calc(${width}px - 2 * var(--cell-padding))` }}>
            {children}
        </div>
    );
}

function cellUrl(record: ResourceRecord, name: string) {
    const url = cellState(record, name)?.url;
    return url && isSafeUrl(url) ? url : undefined;
}

// Whether a cell of one line names a related record, by a link to it or a card of it.
function leadsToRecord(record: ResourceRecord, column: Column, panelPath: string) {
    const state = cellState(record, column.name);
    // By its path alone: the server that renders the page doesn't know the panel's origin.
    const isPage = !!state?.url && isSafeUrl(state.url) && pathOf(state.url).startsWith(`${panelPath}/`);
    if (!state?.peek && !isPage) return false;
    return !['wrap', 'list', 'bulleted', 'html'].some((name) => (column as Record<string, unknown>)[name] === true);
}

function CellLink({ url, newTab, children }: { url: string; newTab: boolean; children: ReactNode }) {
    const rows = use(RowsContext)!;
    const className =
        'relative hit-area rounded-sm pointer-coarse:z-1 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
    if (newTab)
        return (
            <a href={url} target="_blank" rel="noopener noreferrer" className={className}>
                {children}
            </a>
        );
    return isPanelUrl(url, rows.panelPath) ? (
        <Link href={url} className={className}>
            {children}
        </Link>
    ) : (
        <a href={url} className={className}>
            {children}
        </a>
    );
}

// A cell with a button of its own can't hold a link, nor can rendered HTML, whose own links a link can't hold.
function isLinkable(column: Column) {
    return (
        !('copyable' in column && column.copyable === true) &&
        !('tooltip' in column && column.tooltip) &&
        !('html' in column && column.html === true) &&
        !('phone' in column && column.phone) &&
        !('action' in column && column.action) &&
        !('openable' in column && column.openable === true) &&
        !withoutClick(column) &&
        !isEditableColumn(column)
    );
}

function withoutClick(column: Column) {
    return 'withoutClick' in column && column.withoutClick === true;
}

// Best first, so that a screen reader names each row's one link after its record.
export function rowLinkColumns(columns: Column[], titleAttribute: string | null | undefined) {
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
export function recordLinkColumn(candidates: string[], record: ResourceRecord) {
    return candidates.find((name) => !cellUrl(record, name));
}

const CONTROLS = 'a[href], button, input, select, textarea, label, [role=button], [role=checkbox], [tabindex]';

// The whole row is a pointer's target while assistive technology lists one link (Inclusive Components' redundant
// click): the press prefetches, and the release follows an Inertia link, as Inertia's `prefetch="click"` does.
export function forwardToRowLink(event: ReactMouseEvent<HTMLElement>) {
    if (!isRowClick(event)) return;
    event.currentTarget.querySelector('a[data-row-link]')?.dispatchEvent(new MouseEvent(event.type, event.nativeEvent));
}

// A table's row takes the clicks of its columns' cells, and a card, which has no other cells, those of its blank space
// too. A menu or a dialog opened from either bubbles its clicks here from outside it.
export function isRowClick(event: ReactMouseEvent<HTMLElement>) {
    const row = event.currentTarget;
    const target = event.target as Element;
    if (!row.contains(target)) return false;
    const cell = target.closest('[data-column]') ?? (row.matches('tr') ? null : row);
    const control = target.closest(CONTROLS);
    if (!cell || !row.contains(cell) || (control && cell.contains(control))) return false;
    if (target.closest('[data-without-click]')) return false;
    return event.type === 'mousedown' || document.getSelection()?.isCollapsed !== false;
}

type RowLinkProps = {
    target: RowTarget;
    panelPath: string;
    focusable: boolean;
    children: ReactNode;
};

// Out of the tab order where the row takes the focus. A panel link prefetches on mousedown, which a pointer sweeping
// across the rows never starts; any other may lead to a page that isn't Inertia's, so it is a plain link.
function RowLink({ target, panelPath, focusable, children }: RowLinkProps) {
    const tabIndex = focusable ? undefined : -1;
    if (!isPanelUrl(target.url, panelPath))
        return (
            <a href={target.url} tabIndex={tabIndex} data-row-link="">
                {children}
            </a>
        );
    if (target.only)
        return (
            <Link
                href={target.url}
                only={target.only}
                preserveState
                preserveScroll
                tabIndex={tabIndex}
                data-row-link=""
            >
                {children}
            </Link>
        );
    // A click prefetch expires immediately by default. A second press would fetch the same edit page again
    // and could replace the form just as its user saves it. Keep it until the usual expiry or a tagged write.
    return (
        <Link
            href={target.url}
            prefetch="click"
            cacheFor={config.get('prefetch.cacheFor')}
            cacheTags={target.cacheTags}
            tabIndex={tabIndex}
            data-row-link=""
        >
            {children}
        </Link>
    );
}

export function SortIcon({ direction }: { direction: false | 'asc' | 'desc' }) {
    if (direction === 'asc') return <ArrowUpIcon />;
    if (direction === 'desc') return <ArrowDownIcon />;
    return (
        <ArrowUpDownIcon className="text-muted-foreground opacity-0 group-hover/button:opacity-100 group-focus-visible/button:opacity-100" />
    );
}

const RECORD_COLOR = '$color';

export function recordColor(record: ResourceRecord): Color | undefined {
    const color = record[RECORD_COLOR];
    return isColor(color) ? color : undefined;
}
