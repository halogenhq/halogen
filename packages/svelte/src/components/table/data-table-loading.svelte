<script lang="ts">
    import type { Resource } from '@halogenhq/core';
    import { showsCards } from '@halogenhq/core/table';
    import { SKELETON_ROWS } from '@/components/table/data-table-grid/skeleton';
    import CardsLoading from '@/components/table/list-cards/cards-loading.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    let { resource }: { resource: Resource } = $props();
    const t = useTranslator();
    const narrow = useIsBelow(() => 'sm');
    const label = $derived(t('table.loading', { label: resource.pluralModelLabel }));
    const columns = $derived(Math.min(Math.max(resource.table.columns.length, 1), 4));
</script>

{#if showsCards(resource, narrow.current)}
    <CardsLoading {label} />
{:else}
    <div
        class="flex flex-col divide-y overflow-hidden rounded-xl border bg-card"
        role="status"
        data-halogen-density={resource.table.density ?? 'compact'}
    >
        <span class="sr-only">{label}</span>
        {#each { length: SKELETON_ROWS + 1 }, row (row)}
            <div
                class={cn(
                    'flex items-center gap-4 px-4',
                    resource.table.density === 'comfortable' ? 'h-12' : 'h-10',
                    row === 0 && 'bg-muted',
                )}
                aria-hidden="true"
            >
                {#each { length: columns }, column (column)}
                    <Skeleton class="h-4 flex-1" />
                {/each}
            </div>
        {/each}
    </div>
{/if}
