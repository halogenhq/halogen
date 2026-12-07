import { MAX_WIDTHS, type FilterValue } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { cn } from 'cn';
import { useId, useState, type CSSProperties, type ReactNode } from 'react';
import { gridColumns } from '@/components/fields/grid';
import { FiltersButton } from '@/components/filters/filters-button';
import { FiltersForm, STACKED_COLUMNS, type FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Sheet, SheetContent, SheetTitle } from '@/components/ui/sheet';
import { modalWidth } from '@/lib/modal-width';
import { useTranslator } from '@/lib/i18n';

/** How wide each column of the dropdown's filters is, in rem, without `filtersFormWidth`. */
const DROPDOWN_COLUMN_REM = 18;

/** The Filters button and what it opens: a modal under `FiltersLayout::Modal` or a sheet on a phone, else a dropdown. */
export function FiltersPopup({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return sheet || props.layout === 'modal' ? (
        <FiltersDialog {...props} sheet={sheet} />
    ) : (
        <FiltersDropdown {...props} />
    );
}

/**
 * The filters in a dropdown behind the Filters button, headed "Filters", with a Reset beside the heading once a filter
 * applies. They take `filtersFormWidth`, or else as many columns of equal width as the form's grid has.
 */
function FiltersDropdown(props: FiltersProps) {
    const t = useTranslator();
    const heading = useId();
    const [open, setOpen] = useState(false);
    const { filtersFormColumns, filtersFormWidth } = props.table;
    const widest = Math.max(...Object.values(gridColumns(filtersFormColumns ?? STACKED_COLUMNS)));
    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger render={<FiltersButton values={props.values} sheet={false} />} />
            <PopoverContent
                align="end"
                aria-labelledby={heading}
                className={cn(
                    'gap-3 p-4',
                    filtersFormWidth
                        ? cn('w-[calc(100vw-var(--spacing)*4)]', MAX_WIDTHS[filtersFormWidth])
                        : 'w-[min(var(--filters-width),calc(100vw-var(--spacing)*4))]',
                )}
                style={{ '--filters-width': `${widest * DROPDOWN_COLUMN_REM}rem` } as CSSProperties}
            >
                <FiltersHeading
                    title={
                        <h2 id={heading} className="font-medium">
                            {t('table.filters.label')}
                        </h2>
                    }
                    values={props.values}
                    onReset={props.onReset}
                />
                <FiltersForm
                    {...props}
                    deferred={defersFilters(props.table, props.layout)}
                    defaultColumns={STACKED_COLUMNS}
                    onApplied={() => setOpen(false)}
                />
            </PopoverContent>
        </Popover>
    );
}

/**
 * The filters in a modal behind the Filters button, as `FiltersLayout::Modal` puts them, or on a phone, whatever the
 * layout, in a sheet from the bottom of the screen behind a "Filters (n)" button. Either waits for Apply unless the
 * table turns deferred filters off, and closes once it applies them.
 */
function FiltersDialog({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const Title = sheet ? SheetTitle : DialogTitle;
    const form = (
        <>
            <FiltersHeading
                title={<Title className="font-medium">{t('table.filters.label')}</Title>}
                values={props.values}
                onReset={props.onReset}
                className="pe-8"
            />
            <FiltersForm
                {...props}
                deferred={defersFilters(props.table, 'modal')}
                defaultColumns={STACKED_COLUMNS}
                onApplied={() => setOpen(false)}
            />
        </>
    );
    const trigger = (
        <FiltersButton values={props.values} sheet={sheet} aria-haspopup="dialog" onClick={() => setOpen(true)} />
    );

    if (sheet)
        return (
            <Sheet open={open} onOpenChange={setOpen}>
                {trigger}
                <SheetContent side="bottom" className="gap-3 overflow-y-auto p-4">
                    {form}
                </SheetContent>
            </Sheet>
        );
    return (
        <Dialog open={open} onOpenChange={setOpen}>
            {trigger}
            <DialogContent className={modalWidth(props.table.filtersFormWidth, 'lg')}>{form}</DialogContent>
        </Dialog>
    );
}

/**
 * The "Filters" heading of a dropdown, a modal or a sheet, `title`, with a Reset beside it once a filter applies, and
 * room for the close button of a modal or a sheet.
 */
function FiltersHeading({
    title,
    values,
    onReset,
    className,
}: {
    title: ReactNode;
    values: Record<string, FilterValue>;
    onReset: () => void;
    className?: string;
}) {
    const t = useTranslator();
    return (
        <div className={cn('flex min-h-8 items-center justify-between gap-2', className)}>
            {title}
            {Object.keys(values).length > 0 && (
                <Button variant="link" size="sm" className="px-0 text-danger-text" onClick={onReset}>
                    {t('table.filters.reset')}
                </Button>
            )}
        </div>
    );
}
