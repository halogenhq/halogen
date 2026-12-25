<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const ChartWidget = lazyPart(chunks.chart, 'ChartWidget');
    const ScreenTable = lazyPart(chunks.screenTable, 'ScreenTable');
    const RecordView = lazyPart(() => import('@/components/record-view/record-view.svelte'), 'RecordView');
</script>

<script lang="ts">
    import type { ScreenPartData, ScreenPartView } from '@halogenhq/core';
    import type { ListParams } from '@halogenhq/core/table';
    import type { Snippet } from 'svelte';
    import HostComponent from '@/components/host-component.svelte';
    import Suspense from '@/components/suspense.svelte';
    import StatsOverviewWidget from '@/components/widgets/stats-overview.svelte';

    let {
        part,
        data,
        index,
        loading,
        place,
        withData,
        onVisit,
        fallback,
    }: {
        part: ScreenPartView;
        data: ScreenPartData;
        index: number;
        loading: boolean;
        place: 'page' | 'answer';
        withData: boolean;
        onVisit: (params: ListParams) => void;
        fallback?: Snippet;
    } = $props();

    const widget = $derived({ name: `part-${index}`, component: part.component ?? '', heading: part.heading });
</script>

{#if data.type === 'stats'}
    <StatsOverviewWidget data={data.stats} heading={part.heading} headingAs={place === 'page' ? 'h2' : 'h5'} />
{:else if data.type === 'widget'}
    <HostComponent name={part.component ?? ''} props={{ widget, props: data.data }} {fallback} />
{:else}
    <Suspense {fallback}>
        {#if data.type === 'chart'}
            <ChartWidget data={data.chart} heading={part.heading} {withData} colorsGroups />
        {:else if data.type === 'table'}
            <ScreenTable
                data={data.table}
                heading={part.heading}
                listUrl={part.listUrl}
                namespace={`part-${index}`}
                source={{ visit: onVisit, loading }}
                inAnswer={place === 'answer'}
            />
        {:else if data.type === 'record'}
            <RecordView {...data.record} fillsPage={false} />
        {/if}
    </Suspense>
{/if}
