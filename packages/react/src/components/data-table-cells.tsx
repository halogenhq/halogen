import { cellState, isColor, type Alignment, type Color, type Column, type ResourceRecord } from '@halogenhq/core';
import { config, Link } from '@inertiajs/react';
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon } from 'lucide-react';
import { createContext, use, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import type { CellEdit } from '@/components/columns/cell-write';
import { ColumnCell, isEditableColumn } from '@/components/columns/column-cell';
import { Checkbox } from '@/components/ui/checkbox';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The cells of a list's rows and cards: a schema column's, which holds its row's link, the selection's checkboxes and
// the row's actions, with what they read of a visit's records through `RowsContext`.

/** The selection and actions columns, which stay first and last whatever the viewer's layout. */
export const SELECT = 'select';
export const EXPAND = 'expand';
export const ACTIONS = 'actions';
/** The selection column's width in pixels, where a pinned column after it starts. */
export const SELECT_WIDTH = 40;

const TITLE_ALIGNMENTS: Record<Alignment, string | undefined> = {
    start: undefined,
    center: 'mx-auto',
    end: 'ms-auto',
};

/** What a row's cells need beyond their column and record, which changes with each visit while the columns don't. */
export type RowsContextValue = {
    target: (record: ResourceRecord) => RowTarget | null;
    /** Selects or deselects the row `id`, or with `range`, the rows from the one clicked last to it, as a shift-click does. */
    selectRow: (id: string, selected: boolean, range: boolean) => void;
    /** The column whose cell holds the link of the row of `record` (see `recordLinkColumn`). */
    linkColumn: (record: ResourceRecord) => string | undefined;
    /** The column of the rows' titles, which stays in view as the others scroll, at a width that leaves them room. */
    title: string | undefined;
    actions: (record: ResourceRecord) => ReactNode;
    panelPath: string;
    /** Whether the rows' links take the focus themselves, as a card's do, which has no row to take it. */
    focusableLinks: boolean;
    /** Whether the rows' links open in a new tab. */
    newTab: boolean;
    /** Where an editable column's cell of `record` writes, or `null` where the user may not change the record. */
    edit: (record: ResourceRecord, column: Column) => CellEdit | null;
    /** The record action named `name` that a click on a column's value runs, unless the record doesn't offer it. */
    columnAction: (
        record: ResourceRecord,
        name: string,
    ) => { label: string; run: (trigger: HTMLElement) => void } | null;
    /** Whether the rows expand, each by its toggle. */
    expands: boolean;
    expandToggle: (record: ResourceRecord) => ReactNode;
    /** The expansion of the row of `record`, whose key is `rowKey`, while it is expanded. */
    expansion: (record: ResourceRecord, rowKey: string) => ReactNode;
    /** The table's row of `record`, which selects it, on the page that the list shows. */
    row: (record: ResourceRecord) => SelectableRow | undefined;
    /** The tint of the row of `record`, the `index`th of the page: its record's color, or every other row's. */
    tint: (record: ResourceRecord, index: number) => string | undefined;
    /** Whether a click on the row of `record` does something besides following its link: what `click` does. */
    clicks: (record: ResourceRecord, canSelect: boolean) => boolean;
    /**
     * What a press, a release or a click on the row of `record` does, as the table's `record_click` says: it follows
     * the row's link by default, or selects the row, expands it, or previews its record in a modal.
     */
    click: (event: ReactMouseEvent<HTMLElement>, record: ResourceRecord, toggleSelected: () => void) => void;
};
export const RowsContext = createContext<RowsContextValue | null>(null);

/**
 * A cell of a schema column, which holds the link to its row's page in the row's link column. The row takes the focus,
 * and Enter on it follows the link, as a click elsewhere in the row does. A column's value that runs an action is that
 * action's button, and a column `without_click` keeps a click on it from doing what a click on its row does. The
 * table's title, and a `truncate` cell, cut their text to its line.
 */
export function DataCell({
    column,
    value,
    record,
    truncate,
}: {
    column: Column;
    value: unknown;
    record: ResourceRecord;
    truncate?: boolean;
}) {
    const rows = use(RowsContext)!;
    const target = rows.target(record);
    const action =
        'action' in column && typeof column.action === 'string' ? rows.columnAction(record, column.action) : null;
    const url = cellState(record, column.name)?.url;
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
          : target && column.name === rows.linkColumn(record)
            ? (content: ReactNode) => (
                  <RowLink
                      target={target}
                      panelPath={rows.panelPath}
                      focusable={rows.focusableLinks}
                      newTab={rows.newTab}
                  >
                      {content}
                  </RowLink>
              )
            : undefined;
    const editable = isEditableColumn(column);
    const title = column.name === rows.title;
    const ownClick = withoutClick(column) || editable || !!url;
    const cell = (
        <ColumnCell
            column={column}
            value={value}
            record={record}
            link={wrap}
            edit={editable ? rows.edit(record, column) : undefined}
            truncate={truncate || title}
        />
    );
    const kept = ownClick ? <div data-without-click="">{cell}</div> : cell;
    if (!title) return kept;
    // The title's width keeps to the side of the cell that the column aligns its content to, as its header does, and
    // its text cuts itself with an ellipsis, which a box around its lines can't draw.
    return (
        <div className={cn('max-w-48 overflow-hidden @3xl:max-w-80', TITLE_ALIGNMENTS[column.alignment ?? 'start'])}>
            {kept}
        </div>
    );
}

export function ActionsCell({ record }: { record: ResourceRecord }) {
    return use(RowsContext)!.actions(record);
}

export function ExpandCell({ record }: { record: ResourceRecord }) {
    return use(RowsContext)!.expandToggle(record);
}

type SelectableTable = {
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = {
    id: string;
    getCanSelect: () => boolean;
    getIsSelected: () => boolean;
    toggleSelected: (value?: boolean) => void;
};

export function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const t = useTranslator();
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label={t('table.selection.select_page')}
            checked={all || (table.getIsSomePageRowsSelected() && 'indeterminate')}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked === true)}
        />
    );
}

/** A row's checkbox, which a shift-click turns into a range's, from the row clicked last. */
export function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    const t = useTranslator();
    const rows = use(RowsContext)!;
    return (
        <Checkbox
            aria-label={t('table.selection.select_row')}
            checked={row.getIsSelected()}
            onCheckedChange={(checked, details) =>
                rows.selectRow(row.id, checked === true, isShiftEvent(details.event))
            }
        />
    );
}

function isShiftEvent(event: Event | undefined) {
    return event instanceof MouseEvent || event instanceof KeyboardEvent ? event.shiftKey : false;
}

/** The horizontal padding of a cell, which a column's fixed width includes. */
const CELL_PADDING = 24;

/** A cell grows to fit its content, so the content of a column of a fixed width is cut at that width. */
export function Fixed({ width, children }: { width: number | undefined; children: ReactNode }) {
    if (width === undefined) return children;
    return (
        <div className="truncate" style={{ maxWidth: width - CELL_PADDING }}>
            {children}
        </div>
    );
}

/**
 * The link of a cell to the URL that its row carries for it, in place of the row's link: an Inertia visit into the
 * panel, a plain link anywhere else, and to a new tab when the column says so.
 */
function CellLink({ url, newTab, children }: { url: string; newTab: boolean; children: ReactNode }) {
    const rows = use(RowsContext)!;
    const className =
        'rounded-sm underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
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

/**
 * Whether a cell may be a link: one with its own button, such as a copyable text's, the trigger of a text's tooltip or
 * a value that runs an action, can't hold one, nor can rendered HTML, whose own links a link can't hold, nor a column
 * whose clicks the row doesn't take.
 */
function isLinkable(column: Column) {
    return (
        !('copyable' in column && column.copyable === true) &&
        !('tooltip' in column && column.tooltip) &&
        !('html' in column && column.html === true) &&
        !('action' in column && column.action) &&
        !withoutClick(column) &&
        !isEditableColumn(column)
    );
}

/** Whether the row leaves the column's clicks to its cells, as `without_click` sets it. */
function withoutClick(column: Column) {
    return 'withoutClick' in column && column.withoutClick === true;
}

/**
 * The columns that may hold their rows' links, of the `columns` that the table shows, best first, so that a screen
 * reader names each row's one link after its record: the record's title column, then the text columns, then the other
 * columns, of those that show on every screen and may hold a link, then those that show from a width.
 */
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
    return candidates.find((name) => !cellState(record, name)?.url);
}

/** What a cell holds that a click works on, rather than following the row's link. */
const CONTROLS = 'a[href], button, input, select, textarea, label, [role=button], [role=checkbox], [tabindex]';

/**
 * A press, its release or a click elsewhere in a row's cells goes to the row's link, with its modifier keys, so that
 * the whole row is a target for a pointer while assistive technology lists one link (Inclusive Components' redundant
 * click): the press prefetches the link's page, and the release follows an Inertia link, as Inertia's `prefetch="click"`
 * visits on mouseup, while the click follows a plain one. A control of the cell's own, a column `without_click`, and a
 * release or a click that ends a selection of the row's text, keep theirs. A card forwards its clicks as a row does.
 */
export function forwardToRowLink(event: ReactMouseEvent<HTMLElement>) {
    if (!isRowClick(event)) return;
    event.currentTarget.querySelector('a[data-row-link]')?.dispatchEvent(new MouseEvent(event.type, event.nativeEvent));
}

/**
 * Whether a press, a release or a click on a row's cell is the row's own: neither on a control of the cell's own, nor
 * on a column `without_click`, nor a release or a click that ends a selection of the row's text.
 */
export function isRowClick(event: ReactMouseEvent<HTMLElement>) {
    const row = event.currentTarget;
    const target = event.target as Element;
    const cell = target.closest('[data-column]');
    const control = target.closest(CONTROLS);
    if (!cell || !row.contains(cell) || (control && cell.contains(control))) return false;
    if (target.closest('[data-without-click]')) return false;
    return event.type === 'mousedown' || document.getSelection()?.isCollapsed !== false;
}

/**
 * Where a row leads, and the cache tags of its prefetch, or the props of the page that it reloads alone, as a simple
 * resource's row does to open its modal, with no prefetch.
 */
export type RowTarget = { url: string; cacheTags: string[]; only?: string[] };

type RowLinkProps = {
    target: RowTarget;
    panelPath: string;
    /** Whether the link takes the focus itself, as a card's does, rather than its row. */
    focusable: boolean;
    /** Whether the link opens in a new tab. */
    newTab: boolean;
    children: ReactNode;
};

/**
 * What names the record in a cell, as the link to its row's URL, out of the tab order where the row takes the focus. A
 * URL into the panel is an Inertia link that prefetches on mousedown, which a pointer sweeping across the rows never
 * starts; any other, and one that opens in a new tab, is a plain link, since it may lead to a page that isn't
 * Inertia's.
 */
function RowLink({ target, panelPath, focusable, newTab, children }: RowLinkProps) {
    const tabIndex = focusable ? undefined : -1;
    if (newTab || !isPanelUrl(target.url, panelPath))
        return (
            <a
                href={target.url}
                tabIndex={tabIndex}
                data-row-link=""
                {...(newTab ? { target: '_blank', rel: 'noopener noreferrer' } : {})}
            >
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
    return <ArrowUpDownIcon className="text-muted-foreground" />;
}

/** The key under which a row carries the color that the table's `record_color` gives its record. */
const RECORD_COLOR = '$color';

/** The color that the table's `record_color` gives `record`, if any. */
export function recordColor(record: ResourceRecord): Color | undefined {
    const color = record[RECORD_COLOR];
    return isColor(color) ? color : undefined;
}
