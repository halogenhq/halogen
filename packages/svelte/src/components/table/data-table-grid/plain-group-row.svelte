<script lang="ts">
    import { CELL } from '@/components/table/data-table-cells';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';

    let { columns, title }: { columns: number; title: string } = $props();
</script>

<TableRow class="hover:bg-transparent">
    <TableCell class={cn(CELL, 'h-10 bg-muted')} colspan={columns}>{title}</TableCell>
</TableRow>
