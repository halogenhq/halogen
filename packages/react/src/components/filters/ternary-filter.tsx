import { FilterSelect, stringProp, type FilterProps } from '@/components/filters/filter-select';
import { useTranslator } from '@/lib/i18n';

/** Yes, no or either: `filter[name]` is `1` or `0`, or absent. */
export function TernaryFilter(props: FilterProps) {
    const t = useTranslator();
    const options = [
        { value: '1', label: stringProp(props.filter, 'trueLabel') ?? t('values.true') },
        { value: '0', label: stringProp(props.filter, 'falseLabel') ?? t('values.false') },
    ];
    return <FilterSelect {...props} options={options} />;
}
