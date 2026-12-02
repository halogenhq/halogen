import type { ComponentType } from 'react';
import { TextColumnCell } from '@/components/columns/text-column';
import type { Column, ResourceRecord } from '@/types';

/** The props of a cell in `components/columns`: its column's schema, the record's value and the record. */
export type ColumnCellProps = { column: Column; value: unknown; record: ResourceRecord };

const modules = import.meta.glob<Record<string, ComponentType<ColumnCellProps>>>('./*-column.tsx', {
    eager: true,
});

/**
 * Each `components/columns/<name>-column.tsx` renders the column whose `component` is its PascalCase file
 * name, through its `<Name>Cell` export: `badge-column.tsx` renders `BadgeColumn` with `BadgeColumnCell`.
 */
const cells = new Map(
    Object.entries(modules).flatMap(([path, module]) => {
        const component = path
            .replace(/^\.\/|\.tsx$/g, '')
            .split('-')
            .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
            .join('');
        const cell = module[`${component}Cell`];
        return cell ? [[component, cell] as const] : [];
    }),
);

/** Renders a cell with its column's component, or as text when no built-in renders it. */
export function ColumnCell(props: ColumnCellProps) {
    const Cell = cells.get(props.column.component) ?? TextColumnCell;
    return <Cell {...props} />;
}
