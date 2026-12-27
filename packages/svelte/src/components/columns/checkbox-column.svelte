<script lang="ts">
    import type { CheckboxColumn, ResourceRecord } from '@halogenhq/core';
    import type { CellWrite } from '@halogenhq/core/table';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import { Checkbox } from '@/components/ui/checkbox';

    let {
        column,
        value,
        write,
    }: { column: CheckboxColumn; value: unknown; record: ResourceRecord; write?: CellWrite | null } = $props();
    const cell = useCellWrite(() => write);
</script>

<CellControl error={cell.error}>
    <Checkbox
        bind:checked={() => value === true, (checked) => cell.save(checked === true)}
        disabled={cell.disabled}
        aria-label={column.label}
        aria-invalid={!!cell.error}
        class="transition-none"
    />
</CellControl>
