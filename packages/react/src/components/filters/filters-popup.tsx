import type { FilterValue, Width } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { useId, useState, type ReactNode } from 'react';
import { FiltersButton } from '@/components/filters/filters-button';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/ui/button';
import { DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { modalWidth } from '@/lib/modal-width';
import { useTranslator } from '@/lib/i18n';

/** The dropdown's width of each `filtersFormWidth`, from the panel's container widths, within the room beside it. */
const DROPDOWN_WIDTHS: Record<Width, string> = {
    sm: 'w-sm',
    md: 'w-md',
    lg: 'w-lg',
    xl: 'w-xl',
    '2xl': 'w-2xl',
    '3xl': 'w-3xl',
    '4xl': 'w-4xl',
    '5xl': 'w-5xl',
    '6xl': 'w-6xl',
    '7xl': 'w-7xl',
    full: 'w-(--available-width)',
};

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
 * applies. It is `filtersFormWidth` wide, and its form's columns follow that width.
 */
function FiltersDropdown(props: FiltersProps) {
    const t = useTranslator();
    const heading = useId();
    const [open, setOpen] = useState(false);
    const { filtersFormWidth } = props.table;
    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger render={<FiltersButton values={props.values} sheet={false} />} />
            <PopoverContent
                align="end"
                aria-labelledby={heading}
                className={cn(
                    '@container max-w-(--available-width) gap-3 p-4',
                    filtersFormWidth && DROPDOWN_WIDTHS[filtersFormWidth],
                )}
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
            <FiltersForm {...props} deferred={defersFilters(props.table, 'modal')} onApplied={() => setOpen(false)} />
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
        <ResponsiveDialog open={open} onOpenChange={setOpen}>
            {trigger}
            <ResponsiveDialogContent className={modalWidth(props.table.filtersFormWidth, 'lg')}>
                {form}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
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
