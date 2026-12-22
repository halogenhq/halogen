import { searchesOptions, selectOptions, type FilterOf } from '@halogenhq/core/filters';
import { Suspense } from '@/components/suspense';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// The searching list, with its sheet and its virtual rows, loads with the first list that has a filter that searches.
const FilterCombobox = lazyExport(() => import('@/components/filters/filter-combobox'), 'FilterCombobox');

export function SelectFilter(props: FilterProps<FilterOf<'SelectFilter'>>) {
    const t = useTranslator();
    const options = selectOptions(props.filter, t);
    if (!searchesOptions(props.filter, options)) return <FilterSelect {...props} options={options} />;
    return (
        <Suspense fallback={props.popup?.trigger ?? <Skeleton aria-hidden="true" className="h-control w-full" />}>
            <FilterCombobox {...props} options={options} />
        </Suspense>
    );
}
