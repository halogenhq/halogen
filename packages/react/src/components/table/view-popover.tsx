import { FilterIcon, Settings2Icon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';
import type { FiltersProps } from '@/components/filters/table-filters';
import { AliasedIcon } from '@/components/icon';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { controlSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// What the View button opens, the sort, the group, the column manager and the saved views, with the filters on a narrow
// list, loads as it first opens.
const DataTableView = lazyExport(() => import('@/components/table/data-table-view'), 'DataTableView');

type Props = Omit<ComponentProps<typeof DataTableView>, 'filters'> & {
    className?: string;
    // A phone's window shows it as a bottom sheet.
    sheet: boolean;
    // A narrow list's View button holds the filters too, and counts those that apply.
    filters?: FiltersProps;
    activeFilters?: number;
};

export function ViewPopover({ className, sheet, filters, activeFilters: active = 0, ...view }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    return (
        <Popover open={open} onOpenChange={setOpen} presentation={sheet ? 'sheet' : 'popover'}>
            <PopoverTrigger
                render={<Button variant="outline" className={cn('h-control', controlSurface, className)} />}
            >
                <Settings2Icon aria-hidden="true" />
                {t('table.view')}
                {/* The count is the filters', which the funnel says, as the wide list's Filters button does. */}
                {active > 0 && (
                    <>
                        <span
                            className="inline-flex items-center gap-0.5 font-medium text-muted-foreground tabular-nums"
                            aria-hidden="true"
                        >
                            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
                            {active}
                        </span>
                        <span className="sr-only">{t('table.filters.active', { count: active })}</span>
                    </>
                )}
            </PopoverTrigger>
            <PopoverContent align="end" className="responsive-dialog w-80 max-w-(--available-width) p-4">
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-32 w-full" />}>
                    <DataTableView {...view} filters={filters && { ...filters, onApplied: () => setOpen(false) }} />
                </Suspense>
            </PopoverContent>
        </Popover>
    );
}
