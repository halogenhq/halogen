import { FilterSelect, stringProp, type FilterProps } from '@/components/filters/filter-select';

/** Yes, no or either: `filter[name]` is `1` or `0`, or absent. */
export function TernaryFilter(props: FilterProps) {
    const options = [
        { value: '1', label: stringProp(props.filter, 'trueLabel') ?? 'Yes' },
        { value: '0', label: stringProp(props.filter, 'falseLabel') ?? 'No' },
    ];
    return <FilterSelect {...props} options={options} />;
}
