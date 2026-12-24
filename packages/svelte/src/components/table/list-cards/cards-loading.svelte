<script lang="ts">
    import { SKELETON_ROWS } from '@/components/table/data-table-grid/skeleton';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';

    let { label }: { label: string } = $props();
    const isOnCard = useIsOnCard();
</script>

<div class={cn('flex flex-col gap-3', isOnCard && 'border-t p-4')} role="status">
    <span class="sr-only">{label}</span>
    {#each { length: SKELETON_ROWS }, row (row)}
        <Skeleton class="h-24 rounded-lg" />
    {/each}
</div>
