<script lang="ts">
    import type { Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import { Deferred, usePage } from '@inertiajs/svelte';
    import { SectionBody, SectionCard } from '@/components/patterns/section';
    import Failed from './failed.svelte';
    import Loading from './loading.svelte';
    import WidgetContent from './widget-content.svelte';

    let {
        widget,
        prop,
        chartSize,
        withData,
        framed,
    }: {
        widget: Widget;
        prop: string;
        chartSize: ChartSize;
        withData: boolean;
        framed?: boolean;
    } = $props();
    const page = usePage();
</script>

<Deferred data={prop}>
    <WidgetContent {widget} {prop} data={page.props[prop]} {chartSize} {withData} />
    {#snippet fallback()}
        <Loading {widget} {chartSize} />
    {/snippet}
    {#snippet rescue()}
        {#if framed}
            <Failed {prop} />
        {:else}
            <SectionCard>
                <SectionBody><Failed {prop} heading={widget.heading} /></SectionBody>
            </SectionCard>
        {/if}
    {/snippet}
</Deferred>
