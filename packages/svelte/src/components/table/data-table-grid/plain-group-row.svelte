<script lang="ts">
    import { CELL } from '@halogenhq/core/table';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';

    // As high as the group's row that comes, whose button that folds it is the higher.
    let { columns, title, collapsible }: { columns: number; title: string; collapsible: boolean } = $props();
</script>

<TableRow class="hover:bg-transparent">
    <TableCell class={cn(CELL, 'bg-muted py-1')} colspan={columns}>
        <div class={cn('flex items-center font-medium', collapsible && 'min-h-7')}>{title}</div>
    </TableCell>
</TableRow>
