import { cellState } from '@halogenhq/core';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { CheckboxColumnCell } from '@/components/columns/checkbox-column';
import { ReadOnlyChoice } from '@/components/columns/choice';
import type { EditableColumn } from '@/components/columns/editable-cell';
import { TextInputColumnCell } from '@/components/columns/text-input-column';
import { ToggleColumnCell } from '@/components/columns/toggle-column';

// Takes the place of the panel's in the card, which saves no cell, so that no list of choices comes with it.
export function EditableCell({ column, value, record }: ColumnCellProps<EditableColumn>) {
    const cell = { value, record, write: null };
    switch (column.component) {
        case 'ToggleColumn':
            return <ToggleColumnCell column={column} {...cell} />;
        case 'CheckboxColumn':
            return <CheckboxColumnCell column={column} {...cell} />;
        case 'TextInputColumn':
            return <TextInputColumnCell column={column} {...cell} />;
        case 'SelectColumn': {
            const chosen = value === null || value === undefined ? '' : String(value);
            const state = cellState(record, column.name);
            const label = state?.label ?? column.options?.find((option) => option.value === chosen)?.label;
            return <ReadOnlyChoice label={label ?? (chosen || (column.placeholder ?? '—'))} swatch={state?.color} />;
        }
    }
}
