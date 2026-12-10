import { searchesOptions, selectOptions } from '@halogenhq/core/filters';
import { lazy } from 'react';
import { Suspense } from '@/components/suspense';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// The searching list, with its sheet and its virtual rows, loads with the first list that has a filter that searches.
const FilterCombobox = lazy(() =>
    import('@/components/filters/filter-combobox').then((module) => ({ default: module.FilterCombobox })),
);

/**
 * One of the filter's `options`, which the server sends as labels keyed by value, or several of them when it is
 * `multiple`. A `searchable` one, one with more options than a glance takes in, or a relationship filter whose options
 * the page doesn't carry, searches them.
 */
export function SelectFilter(props: FilterProps) {
    const t = useTranslator();
    const options = selectOptions(props.filter, t);
    if (!searchesOptions(props.filter, options)) return <FilterSelect {...props} options={options} />;
    return (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-(--control-h) w-full" />}>
            <FilterCombobox {...props} options={options} />
        </Suspense>
    );
}
