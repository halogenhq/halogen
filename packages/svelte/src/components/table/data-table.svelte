<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A client-side table, with the features that sort and search its records in the browser.
    const ClientDataTable = lazyPart(() => import('@/components/table/client-data-table.svelte'), 'ClientDataTable');
</script>

<script lang="ts">
    import { setContext } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import DataTableLoading from '@/components/table/data-table-loading.svelte';
    import type { DataTableProps, DataTableSlots } from '@/components/table/data-table-props';
    import { SUMMARIES, TAB_COUNTS } from '@/components/table/late-props';
    import ListTable from '@/components/table/list-table.svelte';

    // The counts of the tabs and the summaries of every record come after the rows, and draw the tabs and the footer
    // alone.
    let { tabCounts, summaries, ...list }: DataTableProps & DataTableSlots = $props();
    setContext(TAB_COUNTS, () => tabCounts);
    setContext(SUMMARIES, () => summaries);
</script>

{#if list.resource.table.clientSide && !list.embedded}
    <!-- TanStack takes a table's features as it creates it, so a client-side table waits for its features' chunk and is
    built once, with them. -->
    <Suspense>
        <ClientDataTable {...list} />
        {#snippet fallback()}<DataTableLoading resource={list.resource} />{/snippet}
    </Suspense>
{:else}
    <ListTable {...list} />
{/if}
