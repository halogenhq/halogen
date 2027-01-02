<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const ChartWidget = lazyPart(chunks.chart, 'ChartWidget');
</script>

<script lang="ts">
    import { widgetError, type Chart, type Widget } from '@halogenhq/core';
    import { Deferred, usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Failed, Loading } from '@/components/widgets/widget';

    // The chart of a list's band, once its data and its code have come.
    let { widget, prop, withData }: { widget: Widget; prop: string; withData: boolean } = $props();
    const page = usePage();
    const error = $derived(widgetError(page.props[prop]));
</script>

<Deferred data={prop}>
    {#if error === undefined}
        <Suspense>
            <ChartWidget data={page.props[prop] as Chart} heading={widget.heading} size="band" {withData} />
            {#snippet fallback()}
                <Loading {widget} chartSize="band" />
            {/snippet}
        </Suspense>
    {:else}
        <Failed {prop} {error} />
    {/if}
    {#snippet fallback()}
        <Loading {widget} chartSize="band" />
    {/snippet}
    {#snippet rescue()}
        <Failed {prop} />
    {/snippet}
</Deferred>
