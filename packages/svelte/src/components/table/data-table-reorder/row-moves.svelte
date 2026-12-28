<script lang="ts">
    import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
    import type { RowState } from '@/components/table/data-table-cells';

    let { row }: { row: RowState } = $props();
</script>

<MovesMenu title={row.title}><SortableMoves value={row.key} /></MovesMenu>
