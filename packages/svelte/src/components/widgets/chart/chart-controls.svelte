<script lang="ts">
    import { trim, type Chart } from '@halogenhq/core';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { Button } from '@/components/patterns/button';
    import WidgetSelect from '@/components/widgets/widget-select.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The chart's filter and its toggle, at the end of its title's line.
    let {
        data,
        heading,
        name,
        prop,
        open = $bindable(),
    }: {
        data: Chart;
        // The query string carries the chart's filter under it, as `growth[filter]=yearly`.
        name: string;
        // Picking another filter reloads it alone.
        prop: string;
        heading?: string | null;
        open: boolean;
    } = $props();

    const t = useTranslator();
    const filters = $derived(data.filter?.options.map(({ value, label }) => ({ value, label })) ?? []);
</script>

{#if data.filter}
    <WidgetSelect
        label={trim(t('widgets.chart.filter', { heading: heading ?? '' }))}
        reload={{ name, prop }}
        queryKey="filter"
        value={data.filter.value}
        items={filters}
    />
{/if}
{#if data.collapsible}
    <Button
        variant="ghost"
        size="icon-sm"
        class="-me-1.5"
        aria-expanded={open}
        aria-label={trim(t(open ? 'widgets.chart.collapse' : 'widgets.chart.expand', { heading: heading ?? '' }))}
        onclick={() => (open = !open)}
    >
        <ChevronDownIcon class={open ? 'rotate-180' : undefined} aria-hidden="true" />
    </Button>
{/if}
