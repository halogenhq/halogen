<script module lang="ts">
    const PENDING_CONTROLS = {
        ToggleColumn: 'h-4.5 w-8 rounded-full',
        CheckboxColumn: 'size-4',
        TextInputColumn: 'h-7 w-32',
    };
</script>

<script lang="ts">
    import { cellState, type ResourceRecord } from '@halogenhq/core';
    import type { EditableColumn } from '@/components/columns/editable-cell.svelte';
    import { isBlank } from '@/components/columns/placeholder';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';

    // Takes the width of the control that it stands for, by which the table decides how much room its titles get. A
    // choice shows its label, with the room of its swatch before it and of the control's arrow at its end.
    let {
        column,
        value,
        record,
        editable,
    }: { column: EditableColumn; value: unknown; record: ResourceRecord; editable: boolean } = $props();
    const own = $derived(cellState(record, column.name));
    const label = $derived.by(() => {
        if (column.component !== 'SelectColumn') return undefined;
        const chosen = column.relationship
            ? own?.label
            : column.options?.find((option) => option.value === String(value))?.label;
        return chosen ?? (isBlank(value) ? (column.placeholder ?? '—') : String(value));
    });
</script>

{#if column.component === 'SelectColumn'}
    <span class={cn('block truncate', own?.color && 'ps-3.5', editable && 'pe-9')}>{label}</span>
{:else}
    <Skeleton class={PENDING_CONTROLS[column.component]} />
{/if}
