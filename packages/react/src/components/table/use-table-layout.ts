import { orderedColumns, readLayout, userStorageKey, writeJson, type Resource } from '@halogenhq/core';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ACTIONS, EXPAND, rowLinkColumns, SELECT } from '@/components/table/data-table-cells';
import { usePinnedOffsets, useScrollEdges, useStickyHeader } from '@/hooks/use-table-scrolling';
import { useAuth, usePanel } from '@/lib/panel-context';

type Options = {
    resource: Resource;
    base: string;
    // An embedded table's namespace, which keeps its layout apart from its resource's list.
    namespace?: string;
    narrow: boolean;
    expands: boolean;
};

// The viewer's layout of a list's table, which the browser keeps per user, panel and resource (D22), over the table's
// own, with its density; the columns it shows, which one holds each row's link and which stay in view as the others
// scroll sideways; and the table's elements that the scrolling measures.
export function useTableLayout({ resource, base, namespace, narrow, expands }: Options) {
    const panel = usePanel();
    const auth = useAuth();
    const layoutKey = userStorageKey('layout', { auth, panel }, `${base}${namespace ? `:${namespace}` : ''}`);
    const [layout, setLayout] = useState(() =>
        readLayout(layoutKey, resource.table.columns, resource.table.density ?? undefined),
    );
    useEffect(() => writeJson(layoutKey, layout), [layoutKey, layout]);

    const schemaColumns = useMemo(
        () => new Map(resource.table.columns.map((column) => [column.name, column])),
        [resource.table.columns],
    );
    const shownColumns = useMemo(
        () =>
            orderedColumns(
                layout,
                resource.table.columns.map((column) => column.name),
            ).flatMap((name) => (layout.columnVisibility[name] === false ? [] : (schemaColumns.get(name) ?? []))),
        [layout, resource.table.columns, schemaColumns],
    );
    const linkColumns = useMemo(
        () => rowLinkColumns(shownColumns, resource.recordTitleAttribute),
        [shownColumns, resource.recordTitleAttribute],
    );
    // The selection, the row's title and its actions stay in view as the other columns scroll sideways, as do the
    // columns that the viewer pins, after the selection. On a phone, the title would take the width that the rest
    // scrolls through, so it scrolls with them. The title is the record's title column where the table shows it, which
    // keeps its place though another column holds the row's link, as a copyable title does.
    const titleColumn =
        shownColumns.find((column) => column.name === resource.recordTitleAttribute)?.name ?? linkColumns[0];
    const title = !narrow && titleColumn && !layout.pinned.includes(titleColumn) ? titleColumn : undefined;
    const actionsPosition = resource.table.recordActionsPosition ?? 'afterColumns';
    const columnPinning = useMemo(() => {
        const toggle = expands ? [EXPAND] : [];
        const lead = {
            afterColumns: [SELECT, ...toggle],
            beforeColumns: [SELECT, ...toggle, ACTIONS],
            beforeCells: [ACTIONS, SELECT, ...toggle],
        };
        return {
            start: [...lead[actionsPosition], ...layout.pinned, ...(title ? [title] : [])],
            end: actionsPosition === 'afterColumns' ? [ACTIONS] : [],
        };
    }, [actionsPosition, layout.pinned, title, expands]);

    const tableElement = useRef<HTMLTableElement>(null);
    const frame = useRef<HTMLDivElement>(null);
    const head = useRef<HTMLTableSectionElement>(null);
    // The box that the table scrolls sideways in, in state so that a table mounted anew is measured anew.
    const [scrollBox, setScrollBox] = useState<HTMLDivElement | null>(null);
    const tableRef = useCallback((table: HTMLTableElement | null) => {
        tableElement.current = table;
        // The registry's table scrolls in the container it wraps itself in.
        setScrollBox(table?.parentElement instanceof HTMLDivElement ? table.parentElement : null);
    }, []);
    // The table mounts anew as the list leaves its cards or a lazy part above it loads, and its scroller with it, which
    // these then measure again.
    useStickyHeader(scrollBox, head);
    useScrollEdges(frame, scrollBox);
    usePinnedOffsets(scrollBox, JSON.stringify(columnPinning));

    // A pinned column keeps the width it renders at.
    const widthOf = (id: string) =>
        tableElement.current?.querySelector<HTMLElement>(`th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    return {
        layout,
        setLayout,
        schemaColumns,
        shownColumns,
        linkColumns,
        title,
        columnPinning,
        tableElement,
        tableRef,
        frame,
        head,
        widthOf,
    };
}
