import { FilterCombobox } from '@/components/filters/filter-combobox';
import { FilterSelect, selectOptions, type FilterProps } from '@/components/filters/filter-select';
import { useTranslator } from '@/lib/i18n';

/**
 * One of the filter's `options`, which the server sends as labels keyed by value, or several of them when it is
 * `multiple`. A `searchable` one, or a relationship filter whose options the page doesn't carry, searches them.
 */
export function SelectFilter(props: FilterProps) {
    const t = useTranslator();
    const { filter } = props;
    if (filter.searchable === true || (filter.relationship !== undefined && filter.options === undefined))
        return <FilterCombobox {...props} />;
    return <FilterSelect {...props} options={selectOptions(filter, t)} />;
}
