import { Settings2Icon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { controlSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// What the Display button opens, the layout, the sort, the group and the columns, loads as it first opens.
const DataTableDisplay = lazyExport(() => import('@/components/table/data-table-display'), 'DataTableDisplay');

type Props = ComponentProps<typeof DataTableDisplay> & {
    // A phone's window shows it as a bottom sheet.
    sheet: boolean;
    className?: string;
};

export function DisplayPopover({ sheet, className, ...display }: Props) {
    const t = useTranslator();
    return (
        <Popover presentation={sheet ? 'sheet' : 'popover'}>
            <PopoverTrigger
                render={
                    <Button
                        variant="outline"
                        className={cn('h-control @max-md/list:w-control @max-md/list:px-0', controlSurface, className)}
                    />
                }
            >
                <Settings2Icon aria-hidden="true" />
                <span className="@max-md/list:sr-only">{t('table.display')}</span>
            </PopoverTrigger>
            <PopoverContent align="end" className="responsive-dialog w-96 max-w-(--available-width) p-4">
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-32 w-full" />}>
                    <DataTableDisplay {...display} />
                </Suspense>
            </PopoverContent>
        </Popover>
    );
}
