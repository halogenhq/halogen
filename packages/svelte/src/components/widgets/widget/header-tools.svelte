<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const ChartControls = lazyPart(() => import('@/components/widgets/chart/chart-controls.svelte'), 'ChartControls');
    const ChartTools = lazyPart(() => import('@/components/widgets/chart/chart-tools.svelte'), 'ChartTools');
</script>

<script lang="ts">
    import { widgetError, widgetProp, type Chart, type Widget } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';

    // The chart's legend and controls come with its data.
    let {
        widget,
        open = $bindable(),
        withData = $bindable(),
    }: { widget: Widget; open: boolean; withData: boolean } = $props();

    const page = usePage();
    const prop = $derived(widgetProp(widget.name));
    const held = $derived(page.props[prop]);
    const data = $derived(widgetError(held) === undefined ? (held as Chart | undefined) : undefined);
</script>

{#if data}
    <Suspense>
        <ChartTools bind:withData {data} heading={widget.heading} shown={open}>
            {#snippet controls()}
                <ChartControls bind:open {data} name={widget.name} {prop} heading={widget.heading} />
            {/snippet}
        </ChartTools>
    </Suspense>
{/if}
