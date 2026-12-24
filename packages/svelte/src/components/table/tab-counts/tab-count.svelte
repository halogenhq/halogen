<script lang="ts">
    import { colorClass, type TableTab } from '@halogenhq/core';
    import { cappedCount } from '@halogenhq/core/table';
    import { getContext } from 'svelte';
    import { TAB_COUNTS } from '@/components/table/late-props';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // Nothing to count is quiet, and a status colour marks records that wait.
    let { tab, countLimit }: { tab: TableTab; countLimit?: number | null } = $props();
    const t = useTranslator();
    const counts = getContext<(() => Record<string, number> | null | undefined) | undefined>(TAB_COUNTS);
    const count = $derived(counts?.()?.[tab.name]);
    const capped = $derived(count === undefined ? null : cappedCount(count, countLimit));
</script>

{#if count === undefined}
    <Skeleton class="h-7 w-10" aria-hidden="true" />
{:else}
    <span
        class={cn(
            'text-2xl/7 tabular-nums @5xl/band:text-[1.75rem]/8',
            count === 0
                ? 'font-medium text-muted-foreground'
                : cn('font-semibold tracking-tight', tab.badgeColor && colorClass(tab.badgeColor, 'text')),
        )}
    >
        {capped === null ? count : t('table.tabs.capped_count', { count: capped })}
    </span>
{/if}
