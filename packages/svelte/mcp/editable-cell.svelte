<script lang="ts">
    import type { ResourceRecord } from '@halogenhq/core';
    import CheckboxColumnCell from '@/components/columns/checkbox-column.svelte';
    import type { EditableColumn } from '@/components/columns/editable-cell.svelte';
    import TextInputColumnCell from '@/components/columns/text-input-column.svelte';
    import ToggleColumnCell from '@/components/columns/toggle-column.svelte';
    import Choice from './choice.svelte';

    // Takes the place of the panel's in the card, which saves no cell, so that no list of choices comes with it.
    let { column, value, record }: { column: EditableColumn; value: unknown; record: ResourceRecord } = $props();
</script>

{#if column.component === 'ToggleColumn'}
    <ToggleColumnCell {column} {value} {record} write={null} />
{:else if column.component === 'CheckboxColumn'}
    <CheckboxColumnCell {column} {value} {record} write={null} />
{:else if column.component === 'SelectColumn'}
    <Choice {column} {value} {record} />
{:else}
    <TextInputColumnCell {column} {value} {record} write={null} />
{/if}
