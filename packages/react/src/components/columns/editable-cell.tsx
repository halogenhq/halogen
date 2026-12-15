import type { BuiltinColumn } from '@halogenhq/core';
import { cellWrite, type CellEdit } from '@/components/columns/cell-write';
import { CheckboxColumnCell } from '@/components/columns/checkbox-column';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { SelectColumnCell } from '@/components/columns/select-column';
import { TextInputColumnCell } from '@/components/columns/text-input-column';
import { ToggleColumnCell } from '@/components/columns/toggle-column';

export type EditableColumn = Extract<
    BuiltinColumn,
    { component: 'ToggleColumn' | 'CheckboxColumn' | 'SelectColumn' | 'TextInputColumn' }
>;

// A chunk of its own, so that a list whose cells only show their values loads none of the controls.
export function EditableCell({
    column,
    edit,
    ...shown
}: Omit<ColumnCellProps<EditableColumn>, 'write'> & { edit: CellEdit | null | undefined }) {
    const cell = { ...shown, write: edit ? cellWrite(edit, column) : null };
    switch (column.component) {
        case 'ToggleColumn':
            return <ToggleColumnCell column={column} {...cell} />;
        case 'CheckboxColumn':
            return <CheckboxColumnCell column={column} {...cell} />;
        case 'SelectColumn':
            return <SelectColumnCell column={column} optionsUrl={edit?.optionsUrl} {...cell} />;
        case 'TextInputColumn':
            return <TextInputColumnCell column={column} {...cell} />;
    }
}
