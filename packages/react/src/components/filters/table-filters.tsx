import type { FilterProps } from '@/components/filters/filter-select';
import { QueryFilter } from '@/components/filters/query-filter';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import type { Filter, FilterValue } from '@/types';

type Props = {
    filters: Filter[];
    /** The `filter[..]` values of the query string, by filter name. */
    values: Record<string, FilterValue>;
    onChange: (name: string, value: FilterValue | undefined) => void;
};

/** A table's filters, each rendered by the component its schema names. Unknown components render nothing. */
export function TableFilters({ filters, values, onChange }: Props) {
    return filters.map((filter) => {
        const props: FilterProps = {
            filter,
            value: values[filter.name],
            onChange: (value) => onChange(filter.name, value),
        };
        switch (filter.component) {
            case 'TernaryFilter':
                return <TernaryFilter key={filter.name} {...props} />;
            case 'SelectFilter':
                return <SelectFilter key={filter.name} {...props} />;
            case 'QueryFilter':
                return <QueryFilter key={filter.name} {...props} />;
            default:
                return null;
        }
    });
}
