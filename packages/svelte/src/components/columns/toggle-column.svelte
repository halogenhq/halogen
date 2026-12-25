<script lang="ts">
    import type { ResourceRecord, ToggleColumn } from '@halogenhq/core';
    import type { CellWrite } from '@halogenhq/core/table';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import { ToggleSwitch } from '@/components/fields/toggle';

    let {
        column,
        value,
        write,
    }: { column: ToggleColumn; value: unknown; record: ResourceRecord; write?: CellWrite | null } = $props();
    const cell = useCellWrite(() => write);
</script>

<CellControl error={cell.error}>
    <ToggleSwitch
        bind:checked={() => value === true, (checked) => cell.save(checked)}
        disabled={cell.disabled}
        onIcon={column.onIcon}
        offIcon={column.offIcon}
        onColor={column.onColor}
        offColor={column.offColor}
        aria-label={column.label}
        aria-invalid={!!cell.error}
    />
</CellControl>
