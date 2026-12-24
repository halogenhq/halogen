import type { Resource } from '@halogenhq/core';

type Options = {
    // The table's own, which starts the ids of the expansions.
    id: string;
    readonly resource: Resource;
    readonly embedded: boolean;
    // Whether the page draws a row's expansion from the row's own data, as the Activity page does, rather than the
    // table's infolist.
    readonly isDrawn: boolean;
};

export type RowExpansion = ReturnType<typeof useRowExpansion>;

// The rows that show their expansion, which loads as a prop of the list's page, so that an embedded table has none.
export function useRowExpansion(options: Options) {
    const infolist = $derived(options.embedded ? undefined : (options.resource.table.expansion ?? undefined));
    const expands = $derived(!!infolist || options.isDrawn);
    let expanded = $state.raw<Record<string, boolean>>({});
    return {
        get infolist() {
            return infolist;
        },
        get expands() {
            return expands;
        },
        isExpanded: (key: string) => !!expanded[key],
        toggle: (key: string) => {
            if (expanded[key]) {
                expanded = Object.fromEntries(Object.entries(expanded).filter(([shown]) => shown !== key));
            } else {
                expanded = options.resource.table.expandSingle ? { [key]: true } : { ...expanded, [key]: true };
            }
        },
        idOf: (key: string) => `${options.id}-expansion-${encodeURIComponent(key)}`,
    };
}
