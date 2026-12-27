import { readLayout, userStorageKey, writeLayout, type Resource } from '@halogenhq/core';
import { tableColumns } from '@halogenhq/core/table';
import { useEffect, useMemo, useRef, useState } from 'react';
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
// own, with its density; and the columns it shows, which one holds each row's link and which stay in view as the others
// scroll sideways.
export function useTableLayout({ resource, base, namespace, narrow, expands }: Options) {
    const panel = usePanel();
    const auth = useAuth();
    const layoutKey = userStorageKey('layout', { auth, panel }, `${base}${namespace ? `:${namespace}` : ''}`);
    const [layout, setLayout] = useState(() =>
        readLayout(layoutKey, resource.table.columns, resource.table.density ?? undefined),
    );
    useEffect(
        () => writeLayout(layoutKey, resource.table.columns, layout),
        [layoutKey, resource.table.columns, layout],
    );

    const schemaColumns = useMemo(
        () => new Map(resource.table.columns.map((column) => [column.name, column])),
        [resource.table.columns],
    );
    const columns = useMemo(
        () => tableColumns(resource, { layout, narrow, expands }),
        [resource, layout, narrow, expands],
    );

    const tableElement = useRef<HTMLTableElement>(null);

    // A pinned column keeps the width it renders at.
    const widthOf = (id: string) =>
        tableElement.current?.querySelector<HTMLElement>(`thead th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    return {
        layout,
        setLayout,
        schemaColumns,
        columns,
        tableElement,
        widthOf,
    };
}
