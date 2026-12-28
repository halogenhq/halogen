import { readLayout, userStorageKey, writeLayout, type Resource, type TableLayout } from '@halogenhq/core';
import { tableColumns } from '@halogenhq/core/table';
import { untrack } from 'svelte';
import { useAuth, usePanel } from '@/lib/panel-context.svelte';

export type LayoutUpdate = TableLayout | ((current: TableLayout) => TableLayout);

type Options = {
    readonly resource: Resource;
    readonly base: string;
    // An embedded table's namespace, which keeps its layout apart from its resource's list.
    readonly namespace: string | undefined;
    readonly narrow: boolean;
    readonly expands: boolean;
};

// The viewer's layout of a list's table, which the browser keeps per user, panel and resource (D22), over the table's
// own, with its density; and the columns it shows, which one holds each row's link and which stay in view as the others
// scroll sideways.
export function useTableLayout(options: Options) {
    const panel = usePanel();
    const auth = useAuth();
    const layoutKey = $derived.by(() => {
        const { base, namespace: name } = options;
        const owner = { auth: auth.current, panel: panel.current };
        return userStorageKey('layout', owner, `${base}${name ? `:${name}` : ''}`);
    });
    let layout = $state.raw(
        untrack(() =>
            readLayout(layoutKey, options.resource.table.columns, options.resource.table.density ?? undefined),
        ),
    );
    $effect(() => writeLayout(layoutKey, options.resource.table.columns, layout));

    const schemaColumns = $derived(new Map(options.resource.table.columns.map((column) => [column.name, column])));
    const columns = $derived(
        tableColumns(options.resource, { layout, narrow: options.narrow, expands: options.expands }),
    );
    let table = $state.raw<HTMLTableElement | null>(null);

    return {
        get layout() {
            return layout;
        },
        setLayout: (next: LayoutUpdate) => {
            layout = typeof next === 'function' ? next(layout) : next;
        },
        get schemaColumns() {
            return schemaColumns;
        },
        get columns() {
            return columns;
        },
        get table() {
            return table;
        },
        set table(element) {
            table = element;
        },
        // A pinned column keeps the width it renders at.
        widthOf: (id: string) =>
            table?.querySelector<HTMLElement>(`thead th[data-column="${CSS.escape(id)}"]`)?.offsetWidth,
    };
}
