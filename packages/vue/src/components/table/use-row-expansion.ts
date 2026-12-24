import type { Resource } from '@halogenhq/core';
import { computed, shallowRef, useId, type ComputedRef } from 'vue';

type Options = {
    resource: ComputedRef<Resource>;
    embedded: () => boolean;
    // Whether the page draws a row's expansion from the row's own data, as the Activity page does, rather than the
    // table's infolist.
    isDrawn: boolean;
};

// The rows that show their expansion, which loads as a prop of the list's page, so that an embedded table has none.
export function useRowExpansion({ resource, embedded, isDrawn }: Options) {
    const tableId = useId();
    const infolist = computed(() => (embedded() ? undefined : (resource.value.table.expansion ?? undefined)));
    const expands = computed(() => !!infolist.value || isDrawn);
    const expanded = shallowRef<Record<string, boolean>>({});
    const toggleExpanded = (rowKey: string) => {
        const current = expanded.value;
        expanded.value = current[rowKey]
            ? Object.fromEntries(Object.entries(current).filter(([shown]) => shown !== rowKey))
            : resource.value.table.expandSingle
              ? { [rowKey]: true }
              : { ...current, [rowKey]: true };
    };
    const expansionId = (rowKey: string) => `${tableId}-expansion-${encodeURIComponent(rowKey)}`;
    return { infolist, expands, expanded, toggleExpanded, expansionId };
}
