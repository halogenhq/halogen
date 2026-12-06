import type { AnyComponent, EntryStates, RepeatableEntry } from '@halogenhq/core';
import type { ReactNode } from 'react';
import * as grid from '@/components/fields/grid';

/** Renders the components of a schema in a grid of `columns` columns, with the values and URLs of `states`. */
export type RenderSchema = (
    components: AnyComponent[],
    columns: grid.Responsive<number>,
    states: EntryStates,
) => ReactNode;

/**
 * One card per related record, each showing the entry's `children` with that record's values in `columns` columns.
 * The cards stack, or lie in a grid of `grid` columns. Without a record it shows its `placeholder`.
 */
export function RepeatableEntryContent({
    component,
    value,
    renderSchema,
}: {
    component: RepeatableEntry;
    value: unknown;
    renderSchema: RenderSchema;
}) {
    const items = Array.isArray(value) ? value.filter(isEntryStates) : [];
    if (!items.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    const columns = grid.gridColumns(component.columns);
    return (
        <grid.GridLayout columns={grid.gridColumns(component.grid ?? {})} className="gap-3">
            {items.map((item, index) => (
                <div key={index} className="min-w-0 rounded-lg border p-4">
                    {renderSchema(component.children, columns, item)}
                </div>
            ))}
        </grid.GridLayout>
    );
}

function isEntryStates(item: unknown): item is EntryStates {
    return !!item && typeof item === 'object' && 'values' in item && !!item.values && typeof item.values === 'object';
}
