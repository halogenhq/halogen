<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const ChartTools = lazyPart(() => import('@/components/widgets/chart/chart-tools.svelte'), 'ChartTools');
</script>

<script lang="ts">
    import { recordTitle, trim, type ScreenPartView } from '@halogenhq/core';
    import type { ListParams } from '@halogenhq/core/table';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
    import { Skeleton } from '@/components/ui/skeleton';
    import { StatsCard, StatsLoading, WidgetFrame } from '@/components/widgets/widget-frame';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ScreenData from './screen-data.svelte';
    import { usePartData } from './use-part-data.svelte';

    let { part, index, place }: { part: ScreenPartView; index: number; place: 'page' | 'answer' } = $props();

    const t = useTranslator();
    const headingAs = $derived(place === 'page' ? 'h2' : 'h5');
    let params = $state.raw<ListParams>();
    let withData = $state(false);
    const read = usePartData(
        () => part,
        () => params,
    );
    const { data, loading, failed } = $derived(read.current);
    const chart = $derived(data?.type === 'chart' ? data.chart : undefined);
    // A record's title stands where the program gives the part no heading, and under the one that it gives.
    const title = $derived(data?.type === 'record' ? recordTitle(data.record.resource, data.record.record) : undefined);
    const heading = $derived(part.heading || title);
    // A page's table draws its own card once it shows.
    const awaitsCard = $derived(part.type === 'table' && place === 'page');
</script>

{#snippet placeholder()}
    <div
        role="status"
        aria-label={trim(t('widgets.loading', { heading: part.heading ?? '' }))}
        class="flex flex-col gap-2"
    >
        <Skeleton class="h-6 w-1/3" />
        <Skeleton class="h-48" />
    </div>
{/snippet}

{#snippet framedPlaceholder()}
    <WidgetFrame heading={part.heading} {headingAs}>{@render placeholder()}</WidgetFrame>
{/snippet}

<!-- The part's data, or what stands in its place while it loads and once it failed. -->
{#snippet body()}
    {#if data}
        <ScreenData
            {part}
            {data}
            {index}
            {loading}
            {place}
            {withData}
            onVisit={(next) => (params = next)}
            fallback={awaitsCard ? framedPlaceholder : placeholder}
        />
    {:else if failed}
        <Alert>
            <AlertDescription>{t('widgets.failed')}</AlertDescription>
            <AlertAction>
                <Button variant="outline" size="xs" onclick={read.retry}>{t('widgets.retry')}</Button>
            </AlertAction>
        </Alert>
    {:else}
        {@render placeholder()}
    {/if}
{/snippet}

{#snippet chartTools()}
    <Suspense><ChartTools bind:withData data={chart!} heading={part.heading} colorsGroups /></Suspense>
{/snippet}

<!-- A table is framed as a table, under its own heading, and figures share a card, whose header has theirs. -->
{#if part.type === 'table'}
    <section class={cn(place === 'answer' && !data && 'px-4 py-3')} aria-label={part.heading}>
        {#if awaitsCard && !data}
            <WidgetFrame heading={part.heading} {headingAs}>{@render body()}</WidgetFrame>
        {:else}
            {@render body()}
        {/if}
    </section>
{:else if part.type === 'stats'}
    <section aria-label={part.heading}>
        {#if data}
            {@render body()}
        {:else if failed}
            <StatsCard heading={part.heading} {headingAs}><div class="p-4">{@render body()}</div></StatsCard>
        {:else}
            <StatsLoading heading={part.heading} {headingAs} />
        {/if}
    </section>
{:else}
    <section class="h-full" aria-label={heading}>
        <WidgetFrame
            {heading}
            {headingAs}
            description={title !== heading ? title : undefined}
            tools={chart ? chartTools : undefined}
        >
            {@render body()}
        </WidgetFrame>
    </section>
{/if}
