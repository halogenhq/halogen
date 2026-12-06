import type { BuiltinColumn, Column, CustomColumn, CustomColumnProps, ResourceRecord } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { ColorColumnCell } from '@/components/columns/color-column';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { TextColumnCell } from '@/components/columns/text-column';
import { HostComponent } from '@/components/host-component';

/** The props of a cell in `components/columns`: its column's schema, the record's value and the record. */
export type ColumnCellProps<C> = { column: C; value: unknown; record: ResourceRecord };

/**
 * Any column a table holds: a built-in, or one that no built-in renders, such as a plugin's, whose props are
 * untyped JSON.
 */
type AnyColumn = BuiltinColumn | Column;

const builtins: Record<BuiltinColumn['component'], true> = {
    TextColumn: true,
    IconColumn: true,
    ImageColumn: true,
    ColorColumn: true,
};

function isBuiltin(column: AnyColumn): column is BuiltinColumn {
    return Object.hasOwn(builtins, column.component);
}

/** A column whose cells a component of the host's asset module renders (`halogen::custom::CustomColumn`). */
function isCustomColumn(column: AnyColumn): column is CustomColumn {
    return !isBuiltin(column) && column.custom === 'column';
}

/** Wraps what names the record in a cell in its row's link. */
export type RowLinkWrapper = (content: ReactNode) => ReactNode;

/**
 * Renders a cell with its column's built-in, or the component that the host's asset module registers for it, or as
 * text when neither renders it. `link` wraps a text cell's value in its row's link, which its description and buttons
 * stay out of, and any other cell whole.
 */
export function ColumnCell({ column, link, ...cell }: ColumnCellProps<AnyColumn> & { link?: RowLinkWrapper }) {
    const whole = (content: ReactNode) => (link ? link(content) : content);
    if (isCustomColumn(column)) {
        return whole(<HostComponent<CustomColumnProps> name={column.component} props={{ column, ...cell }} />);
    }
    if (!isBuiltin(column)) {
        const { name, label, sortable, searchable, toggleable } = column;
        return <TextColumnCell column={{ name, label, sortable, searchable, toggleable }} link={link} {...cell} />;
    }
    switch (column.component) {
        case 'TextColumn':
            return <TextColumnCell column={column} link={link} {...cell} />;
        case 'IconColumn':
            return whole(<IconColumnCell column={column} linked={!!link} {...cell} />);
        case 'ImageColumn':
            return whole(<ImageColumnCell column={column} {...cell} />);
        case 'ColorColumn':
            return whole(<ColorColumnCell column={column} {...cell} />);
    }
}
