<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const ChartControls = lazyPart(() => import('@/components/widgets/chart/chart-controls.svelte'), 'ChartControls');
    const ChartKey = lazyPart(() => import('@/components/widgets/chart/chart-key.svelte'), 'ChartKey');
</script>

<script lang="ts">
    import { BAND_FOLDS_BELOW, type Chart, type Widget, widgetError, widgetProp } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { getContext } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import { COUNTS_PLACE, type CountsPlace } from '@/components/table/late-props';
    import { Card } from '@/components/ui/card';
    import WhenShown from '@/components/when-shown.svelte';
    import BandChart from '@/components/widgets/band-chart.svelte';
    import { Loading, Poll, useFold } from '@/components/widgets/widget';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    // A list's counts beside its chart, on one card. The list, which knows its tabs, draws the counts into the place that
    // the page provides (`COUNTS_PLACE`). Folded, the chart leaves its title and the counts go back to the tabs, but on a
    // phone, where they are the tabs.
    let { widget }: { widget: Widget } = $props();

    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    const fold = useFold(BAND_FOLDS_BELOW);
    const shown = $derived(fold.shown);
    let withData = $state(false);
    const id = $props.id();
    const title = `${id}-title`;
    const page = usePage();
    const prop = $derived(widgetProp(widget.name));
    const held = $derived(page.props[prop]);
    const data = $derived(widgetError(held) === undefined ? (held as Chart | undefined) : undefined);
    // The band folds as a whole, so its chart has no toggle of its own.
    const controlled = $derived(data && { ...data, collapsible: undefined });

    const place = getContext<{ element: CountsPlace['element'] } | undefined>(COUNTS_PLACE);
    function setPlace(element: HTMLElement) {
        if (!place) return;
        place.element = element;
        return () => (place.element = null);
    }

    const toggleLabel = $derived.by(() => {
        const headings = widget.heading;
        if (!headings) return t(shown ? 'widgets.hide_unnamed' : 'widgets.show_unnamed');
        return t(shown ? 'widgets.hide' : 'widgets.show', { headings });
    });
</script>

<Card class="@container/band gap-0 py-0" data-halogen-card="">
    <div class="flex flex-col @5xl/band:flex-row">
        {#if phone.current || shown}
            <div
                class="flex min-h-18.25 shrink-0 border-b sm:min-h-14.25 @5xl/band:w-66 @5xl/band:border-e @5xl/band:border-b-0"
                {@attach setPlace}
            ></div>
        {/if}
        <section
            class="flex min-w-0 flex-1 flex-col gap-2 px-4 py-2 sm:py-3"
            aria-labelledby={widget.heading ? title : undefined}
            data-halogen-widget={widget.name}
        >
            {#if widget.pollingInterval != null}
                <Poll {prop} interval={widget.pollingInterval} />
            {/if}
            <div class="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1">
                {#if widget.heading}
                    <h2 class="min-w-0 truncate text-sm font-medium" id={title}>{widget.heading}</h2>
                {/if}
                {#if shown && data}
                    <Suspense><ChartKey {data} heading={widget.heading} /></Suspense>
                {/if}
                <div class="ms-auto flex shrink-0 items-center gap-1">
                    {#if shown && controlled}
                        <Suspense>
                            <ChartControls data={controlled} name={widget.name} {prop} heading={widget.heading} open />
                        </Suspense>
                        <Button
                            variant="ghost"
                            size="sm"
                            aria-expanded={withData}
                            onclick={() => (withData = !withData)}
                        >
                            {t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data')}
                        </Button>
                    {/if}
                    <Button
                        class="-me-2.5"
                        variant="ghost"
                        size="sm"
                        aria-expanded={shown}
                        aria-controls={shown ? id : undefined}
                        aria-label={toggleLabel}
                        onclick={fold.toggle}
                    >
                        {t(shown ? 'widgets.fold' : 'widgets.unfold')}
                        <ChevronDownIcon
                            class={shown ? 'rotate-180' : undefined}
                            aria-hidden="true"
                            data-icon="inline-end"
                        />
                    </Button>
                </div>
            </div>
            {#if shown && widget.description}
                <p class="text-sm text-muted-foreground">{widget.description}</p>
            {/if}
            {#if shown}
                <div {id}>
                    {#if widget.whenVisible}
                        <WhenShown {prop}>
                            <BandChart {widget} {prop} {withData} />
                            {#snippet fallback()}
                                <Loading {widget} chartSize="band" />
                            {/snippet}
                        </WhenShown>
                    {:else}
                        <BandChart {widget} {prop} {withData} />
                    {/if}
                </div>
            {/if}
        </section>
    </div>
</Card>
