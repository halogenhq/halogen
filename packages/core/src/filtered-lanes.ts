import type { Filter, FilterValue } from './contract.gen';
import { EMPTY_OPTION } from './filters';

// The lanes of `column`, a board's columns or a planner's rows, that the list's own filter of it leaves in, since the
// others hold nothing that the list shows. The lane of the records without a value has an empty key.
export function filteredLanes<Lane extends { key: string }>(
    lanes: Lane[],
    { column }: { column: string },
    filters: Filter[],
    values: Record<string, FilterValue>,
): Lane[] {
    const filter = filters.find(({ name, component }) => name === column && component === 'SelectFilter');
    const value = filter && values[filter.name];
    const kept = typeof value === 'string' ? [value] : Array.isArray(value) ? value : [];
    const left = lanes.filter(({ key }) => kept.includes(key || EMPTY_OPTION));
    return left.length > 0 ? left : lanes;
}
