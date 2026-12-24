import { besideFrom, sidebarSide } from '@halogenhq/core/filters';
import type { FiltersProps } from '@/components/filters/table-filters';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { lazyExport } from '@/lib/lazy';

// A list's filters beside it, above, below or in a sidebar, load with the first list that has them.
const FiltersPanel = lazyExport(() => import('@/components/filters/table-filters'), 'FiltersPanel');

// The filters open behind a button, unless the table lays them out beside the list, which they then are once the list's
// region is wide enough for both, from `besideFrom`'s container size. A list without its toolbar has none.
export function listFilters(props: FiltersProps, toolbar: boolean) {
    const has = toolbar && props.table.filters.length > 0;
    const beside = has ? besideFrom(props.layout) : null;
    const side = beside ? sidebarSide(props.layout) : null;
    // Their place while their controls load: a row of them, as tall as a filter's label and control.
    const panel = (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-16 w-full" />}>
            <FiltersPanel {...props} />
        </Suspense>
    );

    return {
        props: has ? props : undefined,
        beside,
        inline: (
            <div data-shown-from="3xl" className="@max-3xl/list:hidden">
                {panel}
            </div>
        ),
        sidebar: side && { side, content: panel },
    };
}
