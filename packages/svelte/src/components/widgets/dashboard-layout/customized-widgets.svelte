<script lang="ts">
    import type { Dashboard, Widget } from '@halogenhq/core';
    import {
        customizedSpans,
        glide,
        moveWidget,
        orderWidgets,
        showLastWidget,
        widgetLabel,
    } from '@halogenhq/core/dashboard-layout';
    import { gridColumns, gridItem } from '@halogenhq/core/grid';
    import { announce } from '@ui-sdk/core';
    import { flushSync, tick, untrack } from 'svelte';
    import { GridLayout } from '@/components/fields/grid';
    import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
    import { WidgetCard } from '@/components/widgets/widget';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import NoWidgets from './no-widgets.svelte';
    import { useArranging } from './use-arranging';
    import WidgetMenu from './widget-menu.svelte';

    // The widgets of the dashboard that the user customizes, each with a handle and a menu. What they show stays still,
    // so that a finger on a chart opens nothing, and the page asks for no data of theirs again.
    let { dashboard }: { dashboard: Dashboard } = $props();
    const t = useTranslator();
    const { arrange } = useArranging(() => dashboard);
    const instructions = $props.id();
    let root = $state.raw<HTMLElement>();
    const widgets = $derived(dashboard.widgets);
    const tracks = $derived(gridColumns(dashboard.columns));
    const placed = $derived.by(() => {
        const spans = customizedSpans(tracks, widgets);
        return new Map(
            widgets.map((widget, index) => [
                widget.name,
                { widget, index, span: gridItem(tracks, { columnSpan: spans[index] }, 1) },
            ]),
        );
    });
    const inOrder = (names: string[]) => names.flatMap((name) => placed.get(name) ?? []);

    function move(widget: Widget, by: 1 | -1) {
        const total = widgets.length;
        const position = widgets.indexOf(widget) + 1 + by;
        arrange(moveWidget(widget.name, by));
        announce(t('forms.fields.sortable.drop', { label: widgetLabel(widget), position, total }));
    }

    function step(commit: () => void) {
        const play = glide(root ?? null);
        flushSync(commit);
        play();
    }

    // An element that moves in the document loses the focus.
    $effect.pre(() => {
        void widgets;
        const play = glide(untrack(() => root) ?? null);
        const focused = document.activeElement;
        void tick().then(() => {
            play();
            if (document.activeElement === document.body && focused?.isConnected) (focused as HTMLElement).focus();
        });
    });

    let shown = untrack(() => widgets.length);
    $effect(() => {
        if (widgets.length === shown + 1) showLastWidget(root ?? null);
        shown = widgets.length;
    });
</script>

{#if widgets.length === 0}
    <NoWidgets />
{:else}
    <!-- The first widget's tools stand half above it, under the page's buttons. -->
    <div bind:this={root} class="max-sm:pt-5 pointer-coarse:pt-5">
        <SortableInstructions id={instructions} />
        <SortableList
            keys={widgets.map(({ name }) => name)}
            onReorder={(names) => arrange(orderWidgets(names))}
            orientation="grid"
            preview
            {step}
        >
            {#snippet children(order)}
                <GridLayout class="gap-4" columns={tracks}>
                    {#each inOrder(order) as { widget, index, span } (widget.name)}
                        <SortableItem
                            class={cn(
                                'relative min-w-0 rounded-xl data-dragging:opacity-40 data-dragging:shadow-none data-drag-preview:shadow-lg',
                                span.className,
                            )}
                            value={widget.name}
                            style={styleOf(span.style)}
                        >
                            <div
                                class="absolute end-3 top-0 z-1 flex -translate-y-1/2 items-center rounded-lg border bg-popover text-popover-foreground shadow-xs pointer-coarse:gap-4 pointer-coarse:px-2"
                            >
                                <SortableHandle value={widget.name} label={widgetLabel(widget)} {instructions} />
                                <WidgetMenu
                                    {dashboard}
                                    {widget}
                                    isFirst={index === 0}
                                    isLast={index === widgets.length - 1}
                                    {arrange}
                                    onMove={(by) => move(widget, by)}
                                />
                            </div>
                            <div class="group/still h-full opacity-60 in-data-drag-preview:opacity-100" inert>
                                <WidgetCard {widget} still />
                                <!-- What a widget that draws nothing would leave without a place. -->
                                <p
                                    class="hidden h-20 items-center justify-center rounded-xl border border-dashed px-4 text-sm group-has-[section:empty]/still:flex"
                                >
                                    {widgetLabel(widget)}
                                </p>
                            </div>
                        </SortableItem>
                    {/each}
                </GridLayout>
            {/snippet}
        </SortableList>
    </div>
{/if}
