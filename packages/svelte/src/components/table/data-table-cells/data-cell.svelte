<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { useRow, useRows } from './context';
    import LinkedCell from './linked-cell.svelte';
    import TreeCell from './tree-cell.svelte';

    let props: ComponentProps<typeof LinkedCell> = $props();
    const rows = useRows();
    const row = useRow();
    const place = $derived(rows.tree?.column === props.column.name ? row().tree : null);
</script>

{#if rows.tree && place}
    <TreeCell
        {place}
        title={row().title}
        focusable={rows.tree.focusable}
        onToggle={(open) => rows.tree?.toggle(row().key, open)}
    >
        <LinkedCell {...props} />
    </TreeCell>
{:else}
    <LinkedCell {...props} />
{/if}
