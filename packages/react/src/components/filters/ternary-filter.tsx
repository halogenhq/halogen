import { FilterSelect, stringProp, type FilterOption, type FilterProps } from '@/components/filters/filter-select';
import { useTranslator, type Translator } from '@/lib/i18n';
import type { Filter } from '@/types';

/** Yes, no or either: `filter[name]` is `1` or `0`, or absent. */
export function TernaryFilter(props: FilterProps) {
    const t = useTranslator();
    return <FilterSelect {...props} options={ternaryOptions(props.filter, t)} />;
}

/** A ternary filter's choices but the one that doesn't filter. */
export function ternaryOptions(filter: Filter, t: Translator): FilterOption[] {
    return [
        { value: '1', label: stringProp(filter, 'trueLabel') ?? t('values.true') },
        { value: '0', label: stringProp(filter, 'falseLabel') ?? t('values.false') },
    ];
}
