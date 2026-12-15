import { ternaryOptions, type FilterOf } from '@halogenhq/core/filters';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { useTranslator } from '@/lib/i18n';

/** Yes, no or either: `filter[name]` is `1` or `0`, or absent. */
export function TernaryFilter(props: FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter'>>) {
    const t = useTranslator();
    return <FilterSelect {...props} options={ternaryOptions(props.filter, t)} />;
}
