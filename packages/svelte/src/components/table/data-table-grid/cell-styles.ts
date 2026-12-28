import type { ResourceRecord } from '@halogenhq/core';
import { cellStyles as coreCellStyles, type CellLayout as CoreCellLayout } from '@halogenhq/core/table';
import type { Column } from '@tanstack/svelte-table';
import { styleOf } from '@/lib/style';
import type { ListFeatures } from '@/lib/table-features';

type TableColumn = Column<ListFeatures, ResourceRecord, unknown>;

export type CellLayout = CoreCellLayout<TableColumn>;

export function cellStyles(layout: CellLayout) {
    const styles = coreCellStyles(layout);
    return { ...styles, cellStyle: (column: TableColumn) => styleOf(kebabCase(styles.cellStyle(column))) };
}

export function sameLayout({ columns, ...a }: CellLayout, { columns: shown, ...b }: CellLayout) {
    const names = Object.keys(b) as (keyof typeof b)[];
    return (
        names.every((name) => a[name] === b[name]) &&
        columns.length === shown.length &&
        columns.every(({ id }, index) => id === shown[index]?.id)
    );
}

// The attribute takes a property by its CSS name.
function kebabCase(style: Record<string, string>): Record<string, string> {
    return Object.fromEntries(
        Object.entries(style).map(([name, value]) => [
            name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`),
            value,
        ]),
    );
}
