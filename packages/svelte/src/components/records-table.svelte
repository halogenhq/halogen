<script lang="ts">
    import type { ResourcesIndexProps } from '@halogenhq/core';
    import { awaitingLazyStates, withAskedLazyStates, withLazyStates, type LazyStateRows } from '@halogenhq/core/table';
    import type { ComponentProps } from 'svelte';
    import LazyStatesLoader from '@/components/lazy-states-loader.svelte';
    import DataTable from '@/components/table/data-table.svelte';
    import { useAllSummaries } from '@/lib/use-all-summaries.svelte';

    // The lazy columns' values arrive after the rows, asked for by the route keys of the rows that wait for them.
    let {
        lazyStates,
        pageSummaries,
        allSummaries,
        ...props
    }: Omit<ComponentProps<typeof DataTable>, 'summaries'> &
        Pick<ResourcesIndexProps, 'lazyStates' | 'pageSummaries' | 'allSummaries'> = $props();
    const routeKey = $derived(props.resource.recordRouteKeyName);
    const all = useAllSummaries(() => ({ values: allSummaries, query: props.query }));
    // A source that pages its own rows sums up the page's alone.
    const summaries = $derived(
        all.current !== null || pageSummaries ? { page: pageSummaries, all: all.current } : null,
    );
    let asked = $state.raw<LazyStateRows>(new Map());
    const rows = $derived(withLazyStates(props.records, lazyStates, routeKey, asked));
    // A page that answers `null` has no lazy column to ask about. One request asks for a page's worth of rows, which the
    // server reads at once.
    const awaiting = $derived(
        lazyStates === null
            ? []
            : awaitingLazyStates(props.resource.table.columns, rows.data, routeKey).slice(0, props.records.per_page),
    );
</script>

<div class="relative">
    {#if awaiting.length > 0}
        {#key awaiting.join(' ')}
            {const keys = $derived(awaiting)}
            <LazyStatesLoader
                {keys}
                onLoaded={() => (asked = withAskedLazyStates(asked, props.records.data, keys, routeKey))}
            />
        {/key}
    {/if}
    <DataTable {...props} records={rows} {summaries} />
</div>
