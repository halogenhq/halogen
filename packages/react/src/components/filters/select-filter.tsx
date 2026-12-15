import { searchesOptions, selectOptions, type FilterOf } from '@halogenhq/core/filters';
import { lazy } from 'react';
import { Suspense } from '@/components/suspense';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// The searching list, with its sheet and its virtual rows, loads with the first list that has a filter that searches.
const FilterCombobox = lazy(() =>
    import('@/components/filters/filter-combobox').then((module) => ({ default: module.FilterCombobox })),
);

export function SelectFilter(props: FilterProps<FilterOf<'SelectFilter'>>) {
    const t = useTranslator();
    const options = selectOptions(props.filter, t);
    if (!searchesOptions(props.filter, options)) return <FilterSelect {...props} options={options} />;
    return (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-control w-full" />}>
            <FilterCombobox {...props} options={options} />
        </Suspense>
    );
}
