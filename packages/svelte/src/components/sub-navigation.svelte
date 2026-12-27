<script module lang="ts">
    // The fade over each edge of the row where items scroll out of view, as `watchScrollEdges` marks it.
    const FADE = {
        start: 'before:pointer-events-none before:absolute before:inset-y-0 before:start-0 before:z-1 before:w-6 before:bg-linear-to-r before:from-background before:opacity-0 before:transition-opacity before:duration-100 rtl:before:bg-linear-to-l data-[scrolled-start]:before:opacity-100',
        end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-0 after:z-1 after:w-6 after:bg-linear-to-l after:from-background after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-r data-[scrolled-end]:after:opacity-100',
    };
</script>

<script lang="ts">
    import {
        watchScrollEdges,
        type NavigationBadge,
        type SubNavigationItem,
        type SubNavigationPosition,
    } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import PanelLink from '@/components/panel-link.svelte';
    import { RenderHook } from '@/components/render-hook';
    import { NavBadge } from '@/components/shell/nav-main';
    import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useKeptList } from '@/lib/use-kept-list.svelte';
    import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view.svelte';

    // UI SDK's route tabs: each item is a link, the open page selects its own, and the visit that a link starts updates
    // the selection, so the tabs change nothing themselves. Manual activation keeps the arrow keys from starting a visit
    // on each press; Enter follows the focused link. At the start or the end, from `lg` up, the items are a column
    // beside the page.
    let { items, children }: { items?: SubNavigationItem[] | null; children: Snippet } = $props();
    const t = useTranslator();
    const panel = usePanel();
    const page = usePage();
    const position = $derived<SubNavigationPosition>(panel.current.subNavigationPosition ?? 'start');
    const badges = $derived(page.props.subNavigationBadges as Record<string, NavigationBadge> | undefined);
    const keptList = useKeptList();
    const narrow = useIsBelow(() => 'lg');
    let edges = $state.raw<HTMLElement | null>(null);
    let row = $state.raw<HTMLElement | null>(null);
    $effect(() => watchScrollEdges(edges, row));
    const active = $derived(items?.find((item) => item.isActive)?.url ?? null);
    useSelectedTabInView(
        () => row,
        () => active,
    );
    const column = $derived(position !== 'top' && !narrow.current);
    const label = $derived(t('layout.sub_navigation'));
</script>

{#if !items?.length}
    {@render children()}
{:else}
    <div
        data-halogen-sub-navigation={position}
        class={cn(
            'flex min-w-0 gap-3 sm:gap-5',
            column ? 'items-start' : 'flex-col',
            column && position === 'end' && 'flex-row-reverse',
        )}
    >
        <nav aria-label={label} class={cn('min-w-0', column && 'w-56 shrink-0')}>
            <RenderHook hook="subNavigationBefore" />
            <!-- The page stays outside the tabs' root, whose orientation the registry's tab lists in it would take. -->
            <Tabs
                bind:value={() => active, () => {}}
                activation="manual"
                orientation={column ? 'vertical' : 'horizontal'}
                class="flex-col"
            >
                <div bind:this={edges} class={cn('relative', !column && ['-m-1', FADE.start, FADE.end])}>
                    <div bind:this={row} class={cn(!column && 'overflow-x-auto p-1')}>
                        <TabsList
                            variant="line"
                            aria-label={label}
                            class={cn(
                                column
                                    ? 'w-full'
                                    : 'w-max min-w-full justify-start gap-6 p-0 shadow-[inset_0_-1px_var(--border)] group-data-horizontal/tabs:h-11 max-sm:gap-4',
                            )}
                        >
                            {#each items as item (item.url)}
                                <!-- The labels keep the page's edge, and their targets meet between them. -->
                                <TabsTrigger
                                    value={item.url}
                                    aria-current={item.isActive ? 'page' : undefined}
                                    class={cn(
                                        'flex-none group-data-horizontal/tabs:-mx-px group-data-horizontal/tabs:h-full group-data-horizontal/tabs:px-0 group-data-horizontal/tabs:after:bottom-0 group-data-vertical/tabs:min-h-8',
                                        !column &&
                                            'before:absolute before:-inset-x-2 before:inset-y-0 sm:before:-inset-x-3',
                                    )}
                                >
                                    {#snippet render({ props })}
                                        <PanelLink {...props} href={keptList(item.url)}>
                                            <!-- A phone's row has room for the labels of a record's pages alone. -->
                                            {#if item.icon}
                                                <Icon
                                                    name={item.icon}
                                                    class={item.label ? 'max-sm:hidden' : undefined}
                                                />
                                            {/if}
                                            {item.label}
                                            {#if badges?.[item.url]}<NavBadge badge={badges[item.url]} />{/if}
                                        </PanelLink>
                                    {/snippet}
                                </TabsTrigger>
                            {/each}
                        </TabsList>
                    </div>
                </div>
            </Tabs>
            <RenderHook hook="subNavigationAfter" />
        </nav>
        <div class="min-w-0 flex-1">{@render children()}</div>
    </div>
{/if}
