<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A list's tabs load with the first list that has them.
    const DataTableTabs = lazyPart(() => import('@/components/table/data-table-tabs.svelte'), 'DataTableTabs');
</script>

<script lang="ts">
    import type { TableTab } from '@halogenhq/core';
    import { getContext } from 'svelte';
    import { TAB_COUNTS } from '@/components/table/late-props';

    let {
        tabs,
        active,
        countLimit,
        label,
        withoutCounts,
    }: {
        tabs: TableTab[];
        active: string | undefined;
        countLimit?: number | null;
        label: string;
        withoutCounts: boolean;
    } = $props();
    const counts = getContext<() => Record<string, number> | null | undefined>(TAB_COUNTS);
</script>

<DataTableTabs {tabs} {active} {countLimit} {label} counts={withoutCounts ? undefined : (counts?.() ?? undefined)} />
