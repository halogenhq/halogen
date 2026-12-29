<script lang="ts">
    import type { RowState } from '@halogenhq/core/table';
    import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';

    let { row }: { row: RowState } = $props();
</script>

<MovesMenu title={row.title}><SortableMoves value={row.key} /></MovesMenu>
