import type {
    Alignment,
    Column,
    ColumnGroup,
    ContainerSize,
    Resource,
    TableLayout,
    VerticalAlignment,
} from './contract.gen';
import { orderedColumns } from './table-layout';
import { rowLinkColumns } from './table-rows';

// The columns that a list adds to its schema's: the checkboxes, the rows' toggles and their actions.
export const SELECT = 'select';
export const EXPAND = 'expand';
export const ACTIONS = 'actions';
// In pixels, where a pinned column after it starts.
export const SELECT_WIDTH = 40;

export type TableColumns = {
    // In the viewer's order.
    shown: Column[];
    // Those that may hold a row's link, best first.
    links: string[];
    // The one whose cell heads its row.
    recordTitle: string | undefined;
    // The one that stays in view as the row's title.
    title: string | undefined;
    // Those that stay in view at each side as the others scroll sideways.
    pinning: { start: string[]; end: string[] };
};

type ColumnsOptions = {
    layout: TableLayout;
    narrow: boolean;
    expands: boolean;
};

// The selection, the row's title and its actions stay in view as the other columns scroll sideways, as do the columns
// that the viewer pins, after the selection. On a phone, the title would take the width that the rest scrolls through,
// so it scrolls with them. The title is the record's title column where the table shows it, which keeps its place though
// another column holds the row's link, as a copyable title does.
export function tableColumns(
    { table, recordTitleAttribute }: Pick<Resource, 'table' | 'recordTitleAttribute'>,
    { layout, narrow, expands }: ColumnsOptions,
): TableColumns {
    const byName = new Map(table.columns.map((column) => [column.name, column]));
    const shown = orderedColumns(layout, [...byName.keys()]).flatMap((name) =>
        layout.columnVisibility[name] === false ? [] : (byName.get(name) ?? []),
    );
    const links = rowLinkColumns(shown, recordTitleAttribute);
    const recordTitle = shown.find((column) => column.name === recordTitleAttribute)?.name;
    const candidate = recordTitle ?? links[0];
    const title = !narrow && candidate && !layout.pinned.includes(candidate) ? candidate : undefined;
    const position = table.recordActionsPosition ?? 'afterColumns';
    const toggle = expands ? [EXPAND] : [];
    const lead = {
        afterColumns: [SELECT, ...toggle],
        beforeColumns: [SELECT, ...toggle, ACTIONS],
        beforeCells: [ACTIONS, SELECT, ...toggle],
    };
    return {
        shown,
        links,
        recordTitle,
        title,
        pinning: {
            start: [...lead[position], ...layout.pinned, ...(title ? [title] : [])],
            end: position === 'afterColumns' ? [ACTIONS] : [],
        },
    };
}

// Chromium may paint a sticky cell a pixel short of the box's end where the columns' widths have fractions, and the cells
// that scroll under it would show there, so the end's pinned columns stand that far over it.
export const PIN_END_OVERLAP = 1;

// `first` is the id of the first column that the span covers.
export type GroupSpan = { first: string; group: ColumnGroup | undefined; columns: number };

// The headings over the columns `ids`, in the order they show. A group's spans its columns that show side by side,
// above their own headers. A column outside a group heads both rows, so that no empty band runs over the columns that
// no group holds.
export function groupSpans(ids: string[], groups: ColumnGroup[]): GroupSpan[] {
    const spans: GroupSpan[] = [];
    for (const id of ids) {
        const group = groups.find(({ columns }) => columns.includes(id));
        const last = spans.at(-1);
        if (group && last?.group === group) last.columns += 1;
        else spans.push({ first: id, group, columns: 1 });
    }
    return spans;
}

// `text-align` moves a cell's text and its inline boxes, and auto margins a block that the cell holds alone, as an icon
// or a control's placeholder. A cell with a checkbox gets back the end padding that the registry drops for the
// selection's, so that the box lines up with its heading.
const ALIGNMENTS: Record<Alignment, string> = {
    start: 'text-start',
    center: 'in-data-tight:ps-1.75 in-data-tight:pe-0.5 text-center [&:has([role=checkbox])]:pe-(--cell-padding) [&_:is(svg,[data-slot=skeleton]):not(:is(span,button)_*)]:mx-auto',
    end: 'in-data-tight:ps-0.5 in-data-tight:pe-1.75 text-end [&:has([role=checkbox])]:pe-(--cell-padding) [&_:is(svg,[data-slot=skeleton]):not(:is(span,button)_*)]:ms-auto',
};

// The start of a name that is the first of the header's second row, but not of its table: its cells' own.
const UNDER_GROUP: Record<Alignment, string> = {
    start: 'first:ps-(--cell-padding)',
    center: 'first:ps-(--cell-padding) first:in-data-tight:ps-1.75',
    end: 'first:ps-(--cell-padding) first:in-data-tight:ps-0.5',
};

const VERTICAL_ALIGNMENTS: Record<VerticalAlignment, string> = {
    start: 'align-top',
    center: 'align-middle',
    end: 'align-bottom',
};

const VISIBLE_FROM: Record<ContainerSize, string> = {
    xs: 'hidden @xs:table-cell',
    sm: 'hidden @sm:table-cell',
    md: 'hidden @md:table-cell',
    lg: 'hidden @lg:table-cell',
    xl: 'hidden @xl:table-cell',
    '2xl': 'hidden @2xl:table-cell',
    '3xl': 'hidden @3xl:table-cell',
    '4xl': 'hidden @4xl:table-cell',
    '5xl': 'hidden @5xl:table-cell',
    '6xl': 'hidden @6xl:table-cell',
    '7xl': 'hidden @7xl:table-cell',
};

// The classes of a column's cells and its header.
export function columnClass(column: Column | undefined): string | undefined {
    if (!column) return undefined;
    const classes = [
        column.alignment && ALIGNMENTS[column.alignment],
        column.visibleFrom && VISIBLE_FROM[column.visibleFrom],
        column.grow && 'w-full',
    ];
    return classes.filter(Boolean).join(' ') || undefined;
}

// A group's heading stands over the middle of its columns by default.
export function groupClass(group: ColumnGroup): string {
    return ALIGNMENTS[group.alignment ?? 'center'];
}

export function underGroupClass(column: Column | undefined): string {
    return UNDER_GROUP[column?.alignment ?? 'start'];
}

export function verticalClass(column: Column | undefined): string | undefined {
    return column?.verticalAlignment ? VERTICAL_ALIGNMENTS[column.verticalAlignment] : undefined;
}

export function ariaSort(direction: false | 'asc' | 'desc'): 'ascending' | 'descending' | 'none' {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}
