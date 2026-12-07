import type { CheckboxColumn } from '@halogenhq/core';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Checkbox } from '@/components/ui/checkbox';

/** A checkbox named by the column's header, which writes the record's boolean as it is checked. */
export function CheckboxColumnCell({ column, value, write }: ColumnCellProps<CheckboxColumn>) {
    const { error, save, disabled } = useCellWrite(write);
    return (
        <CellControl error={error}>
            <Checkbox
                checked={value === true}
                onCheckedChange={(checked) => save(checked === true)}
                disabled={disabled}
                aria-label={column.label}
                aria-invalid={!!error}
            />
        </CellControl>
    );
}
