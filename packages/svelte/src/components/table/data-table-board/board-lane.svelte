<script lang="ts">
    import { colorClass, type Resource, type TableQuery } from '@halogenhq/core';
    import type { BoardLane } from '@halogenhq/core/board';
    import { cappedCount, type ListParams } from '@halogenhq/core/table';
    import { Part } from '@ui-sdk/svelte/primitive';
    import type { Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import MoreCards from './more-cards.svelte';
    import { useBoardPart } from './parts';

    let {
        lane,
        shown,
        resource,
        query,
        selects,
        loading,
        onVisit,
        children: cards,
    }: {
        lane: BoardLane;
        // How many of the column's records the page holds.
        shown: number;
        // Whether a card can be selected.
        selects: boolean;
        resource: Resource;
        query: TableQuery;
        loading: boolean;
        onVisit: (changes: ListParams) => void;
        children: Snippet;
    } = $props();

    const t = useTranslator();
    const heading = $props.id();
    const label = $derived(lane.label ?? t('table.board.blank'));
    const capped = $derived(cappedCount(lane.total, resource.table.countLimit));
    const size = $derived(query.perPage ?? resource.table.defaultPaginationPageOption);
    // A column that holds fewer than it was asked for has reached the most that a page shows.
    const hasMore = $derived(
        !resource.table.withoutPagination &&
            (query.limits?.[lane.key] ?? size) <= shown &&
            (shown < lane.total || capped !== null),
    );
    const column = useBoardPart('column', () => ({
        value: lane.key,
        label,
        unloaded: Math.max(0, lane.total - shown),
    }));
</script>

<section
    class="flex w-72 shrink-0 snap-start flex-col rounded-xl bg-card-muted outline-ring/50 transition-colors duration-100 has-data-over:bg-accent has-data-over:outline-1 sm:max-w-88 sm:min-w-64 sm:flex-1 contrast-more:outline-1"
    aria-labelledby={heading}
>
    {#snippet named()}
        {#if lane.icon}
            <Icon
                class={cn('size-4 shrink-0', colorClass(lane.color ?? 'gray', 'text'))}
                name={lane.icon}
                aria-hidden="true"
            />
        {:else if lane.color}
            <span class={cn('size-2 shrink-0 rounded-full', colorClass(lane.color, 'solid'))} aria-hidden="true"></span>
        {/if}
        <span class="min-w-0 truncate" id={heading}>{label}</span>
        <span class="ms-auto font-normal text-muted-foreground tabular-nums">
            {capped === null ? lane.total : t('table.tabs.capped_count', { count: capped })}
        </span>
    {/snippet}
    {#if resource.table.heading}
        <h3 class="flex items-center gap-2 px-3 pt-2.5 pb-1.5 text-sm font-medium">{@render named()}</h3>
    {:else}
        <h2 class="flex items-center gap-2 px-3 pt-2.5 pb-1.5 text-sm font-medium">{@render named()}</h2>
    {/if}
    <div class="flex max-h-[70svh] flex-1 flex-col gap-2 overflow-y-auto px-2 pt-1 pb-2">
        <Part
            tag="div"
            part={column}
            props={{
                class: 'flex min-h-16 flex-[1_0_auto] flex-col gap-2',
                'aria-labelledby': heading,
                'aria-rowcount': capped === null ? lane.total : -1,
                'aria-multiselectable': selects || undefined,
                children: cards,
            }}
        />
        {#if hasMore}
            <MoreCards
                label={t('table.board.more_in', { column: label })}
                {loading}
                onMore={() => onVisit({ [`limits[${lane.key}]`]: shown + size })}
            />
        {/if}
    </div>
</section>
