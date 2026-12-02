import { FilterSelect, type FilterOption, type FilterProps } from '@/components/filters/filter-select';
import type { Filter } from '@/types';

/** One of the filter's `options`, which the server sends as labels keyed by value. */
export function SelectFilter(props: FilterProps) {
    return <FilterSelect {...props} options={selectOptions(props.filter)} />;
}

function selectOptions(filter: Filter): FilterOption[] {
    const options = filter.options;
    if (!options || typeof options !== 'object' || Array.isArray(options)) return [];
    return Object.entries(options).map(([value, label]) => ({ value, label: String(label) }));
}
