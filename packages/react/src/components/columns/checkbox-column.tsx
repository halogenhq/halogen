import type { CheckboxColumn } from '@halogenhq/core';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Checkbox } from '@/components/ui/checkbox';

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
                className="transition-none"
            />
        </CellControl>
    );
}
