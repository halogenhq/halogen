import type { ToggleColumn } from '@halogenhq/core';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { ToggleSwitch } from '@/components/fields/toggle';

/** A switch named by the column's header, which writes the record's boolean as it is flipped. */
export function ToggleColumnCell({ column, value, write }: ColumnCellProps<ToggleColumn>) {
    const { error, save, disabled } = useCellWrite(write);
    return (
        <CellControl error={error}>
            <ToggleSwitch
                checked={value === true}
                onCheckedChange={(checked) => save(checked)}
                disabled={disabled}
                onIcon={column.onIcon}
                offIcon={column.offIcon}
                onColor={column.onColor}
                offColor={column.offColor}
                aria-label={column.label}
                aria-invalid={!!error}
            />
        </CellControl>
    );
}
