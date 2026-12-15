import { lazy } from 'react';
import { Suspense } from '@/components/suspense';
import type { FiltersProps } from '@/components/filters/table-filters';
import { FilterButton } from '@/components/patterns/filter-button';

// The dropdown, the modal or the phone's sheet behind the button loads with the first list that has one.
const FiltersPopup = lazy(() =>
    import('@/components/filters/filters-popup').then((module) => ({ default: module.FiltersPopup })),
);

export function FiltersTrigger({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return (
        <Suspense fallback={<FilterButton count={Object.keys(props.values).length} disabled />}>
            <FiltersPopup {...props} sheet={sheet} />
        </Suspense>
    );
}
