import type { FilterProps } from '@/components/filters/filter-select';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import type { Filter } from '@/types';

type Props = {
    filters: Filter[];
    /** The `filter[..]` values of the query string, by filter name. */
    values: Record<string, string>;
    onChange: (name: string, value: string | undefined) => void;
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
            default:
                return null;
        }
    });
}
