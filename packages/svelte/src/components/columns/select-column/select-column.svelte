<script lang="ts">
    import type { ResourceRecord, SelectColumn } from '@halogenhq/core';
    import type { CellWrite } from '@/components/columns/cell-write';
    import OptionsCell from './options-cell.svelte';
    import RelationshipCell from './relationship-cell.svelte';

    let {
        optionsUrl,
        ...cell
    }: {
        column: SelectColumn;
        value: unknown;
        record: ResourceRecord;
        write?: CellWrite | null;
        optionsUrl?: string;
    } = $props();
</script>

{#if cell.column.relationship}<RelationshipCell {...cell} {optionsUrl} />{:else}<OptionsCell {...cell} />{/if}
