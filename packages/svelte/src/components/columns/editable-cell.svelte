<script module lang="ts">
    import type { BuiltinColumn } from '@halogenhq/core';

    export type EditableColumn = Extract<
        BuiltinColumn,
        { component: 'ToggleColumn' | 'CheckboxColumn' | 'SelectColumn' | 'TextInputColumn' }
    >;
</script>

<script lang="ts">
    import type { ResourceRecord } from '@halogenhq/core';
    import { cellWrite, type CellEdit } from '@/components/columns/cell-write';
    import CheckboxColumnCell from '@/components/columns/checkbox-column.svelte';
    import { SelectColumnCell } from '@/components/columns/select-column';
    import TextInputColumnCell from '@/components/columns/text-input-column.svelte';
    import ToggleColumnCell from '@/components/columns/toggle-column.svelte';

    // A chunk of its own, so that a list whose cells only show their values loads none of the controls.
    let {
        column,
        edit,
        ...cell
    }: { column: EditableColumn; value: unknown; record: ResourceRecord; edit?: CellEdit | null } = $props();
    const write = $derived(edit ? cellWrite(edit, column) : null);
</script>

{#if column.component === 'ToggleColumn'}
    <ToggleColumnCell {column} {...cell} {write} />
{:else if column.component === 'CheckboxColumn'}
    <CheckboxColumnCell {column} {...cell} {write} />
{:else if column.component === 'SelectColumn'}
    <SelectColumnCell {column} {...cell} {write} optionsUrl={edit?.optionsUrl} />
{:else}
    <TextInputColumnCell {column} {...cell} {write} />
{/if}
