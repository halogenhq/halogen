<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A page whose chart stands beside the tabs' counts loads them with it.
    const TabCounts = lazyPart(() => import('@/components/table/tab-counts/tab-counts.svelte'), 'TabCounts');
    const CountedPhoneTabs = lazyPart(
        () => import('@/components/table/tab-counts/counted-phone-tabs.svelte'),
        'CountedPhoneTabs',
    );
    // The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
    const SavedViewLayout = lazyPart(
        () => import('@/components/table/saved-views-menu/saved-view-layout.svelte'),
        'SavedViewLayout',
    );
</script>

<script lang="ts">
    import type { Resource, SavedViews, TableLayout } from '@halogenhq/core';
    import type { HeadingLevel } from '@halogenhq/core/table';
    import { getContext, type Snippet } from 'svelte';
    import Portal from '@/components/portal.svelte';
    import { RenderHook } from '@/components/render-hook';
    import Suspense from '@/components/suspense.svelte';
    import { COUNTS_PLACE, type CountsPlace } from '@/components/table/late-props';
    import { Skeleton } from '@/components/ui/skeleton';
    import { Tabs, TabsContent } from '@/components/ui/tabs';
    import { cn } from '@/lib/cn';
    import CountedTabs from './counted-tabs.svelte';
    import ListBody from './list-body.svelte';
    import ListCard from './list-card.svelte';
    import ListHeading from './list-heading.svelte';

    // A list's region: its heading, its tabs and its filters' sidebar around it.
    let {
        element = $bindable(null),
        resource,
        embedded,
        isCard,
        headingLevel,
        headingEnd,
        isFlush,
        narrow,
        savedViews,
        url,
        tab,
        side,
        onLayout,
        onTab,
        children,
        viewsMenu,
        sidebar,
        modals,
    }: {
        element?: HTMLElement | null;
        resource: Resource;
        embedded: boolean;
        // Whether the list lies on a card of its own.
        isCard: boolean;
        // On a card that another part draws.
        isFlush?: boolean;
        // A phone's window, where the tabs that the page counts stand with their counts alone.
        narrow: boolean;
        headingLevel?: HeadingLevel;
        // At the end of the heading's line in an embedded card.
        headingEnd?: Snippet;
        savedViews: SavedViews | null | undefined;
        url: string;
        // The query's tab, or the table's default, or its first, and from a click on another, that one.
        tab: string | undefined;
        // The side of a sidebar of filters.
        side: 'start' | 'end' | null;
        onLayout: (layout: TableLayout) => void;
        onTab: (name: string) => void;
        children?: Snippet;
        // The saved views' menu, at the end of the tabs' row.
        viewsMenu?: Snippet;
        sidebar?: Snippet;
        // The modals of the rows' actions and previews.
        modals?: Snippet;
    } = $props();

    const tabs = $derived(resource.table.tabs ?? []);
    const counts = getContext<CountsPlace | undefined>(COUNTS_PLACE);
    const place = $derived(counts?.element);
    const counted = $derived({
        tabs,
        countLimit: resource.table.countLimit,
        label: resource.navigationLabel,
    });
    const heading = $derived({
        heading: resource.table.heading,
        description: resource.table.description,
        level: headingLevel,
    });
    const isHeaded = $derived(!!(resource.table.heading || resource.table.description));
    // An embedded card's heading is in it, of a widget's size, on the line of its tabs where it has the room.
    const headsCard = $derived(embedded && isCard);
</script>

<div bind:this={element} class={cn('@container/list flex min-w-0 flex-col', !isFlush && 'gap-4')} data-halogen-table="">
    {#if savedViews}
        <Suspense><SavedViewLayout views={savedViews} {url} {onLayout} /></Suspense>
    {/if}
    {#if isHeaded && !headsCard}
        <div class="flex flex-col gap-1"><ListHeading {...heading} /></div>
    {/if}
    {#if !embedded}
        <RenderHook hook="listRecordsTabsStart" />
    {/if}
    {#snippet body()}
        <!-- The tabs' list loads beside the panel, never around it, so that the list stays mounted as it does. -->
        {#if tabs.length > 0 && tab !== undefined}
            <Tabs
                class={isCard ? 'gap-0' : 'gap-4'}
                bind:value={() => tab, (name: string | null) => name !== null && onTab(name)}
            >
                {#if place}
                    <Portal to={place}>
                        <Suspense>
                            {#if narrow}
                                <CountedPhoneTabs {...counted} />
                            {:else}
                                <TabCounts {...counted} active={tab} {onTab} />
                            {/if}
                        </Suspense>
                    </Portal>
                {/if}
                {#if !(narrow && place)}
                    <div
                        class={cn(
                            'flex min-w-0 items-center gap-x-6',
                            isCard && 'border-b px-4',
                            headsCard && 'flex-wrap @2xl/list:flex-nowrap',
                        )}
                    >
                        {#if headsCard && isHeaded}
                            <div
                                class={[
                                    'flex shrink-0 flex-col gap-0.5 pt-4 @2xl/list:py-3.5',
                                    headingEnd ? '@max-2xl/list:flex-1' : '@max-2xl/list:basis-full',
                                ]}
                            >
                                <ListHeading {...heading} inCard />
                            </div>
                        {/if}
                        <div
                            class={[
                                'min-w-0 flex-1 self-end',
                                headingEnd &&
                                    isHeaded &&
                                    '@max-2xl/list:order-1 @max-2xl/list:mt-1 @max-2xl/list:basis-full',
                            ]}
                        >
                            <Suspense>
                                <CountedTabs {...counted} active={tab} withoutCounts={!!place} />
                                {#snippet fallback()}
                                    <div class="flex h-12 items-center">
                                        <Skeleton class="h-6 w-64 max-w-full" aria-hidden="true" />
                                    </div>
                                {/snippet}
                            </Suspense>
                        </div>
                        {#if headsCard && headingEnd}
                            <div class="shrink-0 @max-2xl/list:self-start @max-2xl/list:pt-4">
                                {@render headingEnd()}
                            </div>
                        {/if}
                        {@render viewsMenu?.()}
                    </div>
                {/if}
                {#if !embedded}
                    <RenderHook hook="listRecordsTabsEnd" />
                {/if}
                <TabsContent class="flex flex-col" value={tab}>
                    <ListBody {isCard} {side} {sidebar}>{@render children?.()}</ListBody>
                </TabsContent>
            </Tabs>
        {:else}
            {#if headsCard && (isHeaded || headingEnd)}
                <div class="flex items-baseline gap-4 p-4 [&+*_[data-slot=list-card-band]:first-child]:pt-0">
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5"><ListHeading {...heading} inCard /></div>
                    {@render headingEnd?.()}
                </div>
            {/if}
            {#if !embedded}
                <RenderHook hook="listRecordsTabsEnd" />
            {/if}
            <ListBody {isCard} {side} {sidebar}>{@render children?.()}</ListBody>
        {/if}
    {/snippet}
    {#if isCard || isFlush}
        <ListCard {isFlush}>{@render body()}</ListCard>
    {:else}
        {@render body()}
    {/if}
    {@render modals?.()}
</div>
