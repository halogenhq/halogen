<script lang="ts">
    import { widgetError, type Widget } from '@halogenhq/core';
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
    const error = $derived(widgetError(page.props[prop]));
</script>

{#snippet failed(error?: string)}
    {#if framed}
        <Failed {prop} {error} />
    {:else}
        <SectionCard>
            <SectionBody><Failed {prop} {error} heading={widget.heading} /></SectionBody>
        </SectionCard>
    {/if}
{/snippet}

<Deferred data={prop}>
    {#if error === undefined}
        <WidgetContent {widget} {prop} data={page.props[prop]} {chartSize} {withData} />
    {:else}
        {@render failed(error)}
    {/if}
    {#snippet fallback()}
        <Loading {widget} {chartSize} />
    {/snippet}
    {#snippet rescue()}
        {@render failed()}
    {/snippet}
</Deferred>
