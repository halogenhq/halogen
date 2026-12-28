import { readLayout, userStorageKey, writeLayout, type Resource, type TableLayout } from '@halogenhq/core';
import { tableColumns } from '@halogenhq/core/table';
import { computed, onMounted, shallowRef, watch, type ComputedRef } from 'vue';
import { useAuth, usePanel } from '@/lib/panel-context';

export type LayoutUpdate = TableLayout | ((current: TableLayout) => TableLayout);

type Options = {
    resource: ComputedRef<Resource>;
    base: ComputedRef<string>;
    // An embedded table's namespace, which keeps its layout apart from its resource's list.
    namespace: () => string | undefined;
    narrow: ComputedRef<boolean>;
    expands: ComputedRef<boolean>;
};

// The viewer's layout of a list's table, which the browser keeps per user, panel and resource (D22), over the table's
// own, with its density; and the columns it shows, which one holds each row's link and which stay in view as the others
// scroll sideways.
export function useTableLayout({ resource, base, namespace, narrow, expands }: Options) {
    const panel = usePanel();
    const auth = useAuth();
    const layoutKey = computed(() => {
        const name = namespace();
        const owner = { auth: auth.value, panel: panel.value };
        return userStorageKey('layout', owner, `${base.value}${name ? `:${name}` : ''}`);
    });
    const layout = shallowRef(
        readLayout(layoutKey.value, resource.value.table.columns, resource.value.table.density ?? undefined),
    );
    const setLayout = (next: LayoutUpdate) => {
        layout.value = typeof next === 'function' ? next(layout.value) : next;
    };
    onMounted(() =>
        watch([layoutKey, layout], ([key, kept]) => writeLayout(key, resource.value.table.columns, kept), {
            immediate: true,
        }),
    );

    const schemaColumns = computed(() => new Map(resource.value.table.columns.map((column) => [column.name, column])));
    const columns = computed(() =>
        tableColumns(resource.value, { layout: layout.value, narrow: narrow.value, expands: expands.value }),
    );

    const tableElement = shallowRef<HTMLTableElement | null>(null);

    // A pinned column keeps the width it renders at.
    const widthOf = (id: string) =>
        tableElement.value?.querySelector<HTMLElement>(`thead th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    return { layout, setLayout, schemaColumns, columns, tableElement, widthOf };
}
