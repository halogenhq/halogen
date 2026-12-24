<script lang="ts">
    import { CELL } from '@/components/table/data-table-cells';
    import { Skeleton } from '@/components/ui/skeleton';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { SKELETON_ROWS } from './skeleton';

    let { columns, label }: { columns: number; label: string } = $props();
</script>

{#each { length: SKELETON_ROWS }, row (row)}
    <TableRow
        class="h-10 group-data-[halogen-density=comfortable]/table:h-12 hover:bg-transparent"
        aria-hidden={row > 0 ? true : undefined}
    >
        {#each { length: columns }, column (column)}
            <TableCell class={CELL}>
                <Skeleton class="h-4 w-full max-w-48" />
                {#if row === 0 && column === 0}
                    <span class="sr-only">{label}</span>
                {/if}
            </TableCell>
        {/each}
    </TableRow>
{/each}
