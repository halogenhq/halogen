<script lang="ts">
    import { trim, type Widget } from '@halogenhq/core';
    import { CHART_HEIGHT, type ChartSize } from '@halogenhq/core/chart';
    import { SectionBody, SectionCard } from '@/components/patterns/section';
    import { Skeleton } from '@/components/ui/skeleton';
    import { StatsCard } from '@/components/widgets/widget-frame';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import LinesLoading from './lines-loading.svelte';
    import { showsTable } from './widget-prop';

    let { widget, chartSize = 'regular' }: { widget: Widget; chartSize?: ChartSize } = $props();

    const t = useTranslator();
    const label = $derived(trim(t('widgets.loading', { heading: widget.heading ?? '' })));
    // A widget that sets its placeholder's height holds that much room, as tall as what it shows once loaded, and a chart
    // its own height, so that what follows the widget doesn't move as it shows.
    const height = $derived(
        widget.placeholderHeight ?? (widget.component === 'ChartWidget' ? CHART_HEIGHT[chartSize] : undefined),
    );
</script>

{#if height !== undefined}
    <div role="status" aria-label={label}><Skeleton style={styleOf({ 'block-size': `${height}px` })} /></div>
{:else if widget.component === 'StatsOverviewWidget'}
    <!-- A row of figures, or two on a phone, since only the data says how many there are. -->
    <div class="@container" role="status" aria-label={label}>
        <StatsCard heading={widget.heading} description={widget.description}>
            <Skeleton class="m-4 h-21 rounded-md @max-2xl:h-34" />
        </StatsCard>
    </div>
{:else if showsTable(widget)}
    <SectionCard><SectionBody><LinesLoading {label} heading={widget.heading} /></SectionBody></SectionCard>
{:else}
    <LinesLoading {label} />
{/if}
