import type { FilterValue, Width } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { XIcon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/patterns/button';
import { DialogClose, DialogTitle } from '@/components/ui/dialog';
import { FilterButton } from '@/components/patterns/filter-button';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { modalWidth } from '@/lib/modal-width';
import { useTranslator } from '@/lib/i18n';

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

export function FiltersPopup({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return sheet || props.layout === 'modal' ? <FiltersDialog {...props} /> : <FiltersDropdown {...props} />;
}

function FiltersDropdown(props: FiltersProps) {
    const t = useTranslator();
    const heading = useId();
    const [open, setOpen] = useState(false);
    const { filtersFormWidth } = props.table;
    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger render={<FilterButton count={Object.keys(props.values).length} />} />
            <PopoverContent
                align="end"
                aria-labelledby={heading}
                className={cn(
                    'responsive-dialog @container max-w-(--available-width) gap-3 p-4',
                    filtersFormWidth && DROPDOWN_WIDTHS[filtersFormWidth],
                )}
            >
                <FiltersHeading
                    title={
                        <h2 id={heading} className="text-base font-medium">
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

// On a phone the filters open in a bottom sheet whatever the layout.
function FiltersDialog(props: FiltersProps) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    return (
        <ResponsiveDialog open={open} onOpenChange={setOpen}>
            <FilterButton
                count={Object.keys(props.values).length}
                aria-haspopup="dialog"
                onClick={() => setOpen(true)}
            />
            <ResponsiveDialogContent showCloseButton={false} className={modalWidth(props.table.filtersFormWidth, 'lg')}>
                <FiltersHeading
                    title={<DialogTitle>{t('table.filters.label')}</DialogTitle>}
                    values={props.values}
                    onReset={props.onReset}
                    close={
                        <DialogClose
                            render={<Button variant="ghost" size="icon-sm" className="-me-1" />}
                            aria-label={t('layout.close')}
                        >
                            <XIcon aria-hidden="true" />
                        </DialogClose>
                    }
                />
                <FiltersForm
                    {...props}
                    deferred={defersFilters(props.table, 'modal')}
                    onApplied={() => setOpen(false)}
                    body={DIALOG_BODY}
                />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

function FiltersHeading({
    title,
    values,
    onReset,
    close,
}: {
    title: ReactNode;
    values: Record<string, FilterValue>;
    onReset: () => void;
    // On the heading's row, at its end.
    close?: ReactNode;
}) {
    const t = useTranslator();
    return (
        <div className="flex min-h-8 items-center gap-2">
            <div className="me-auto">{title}</div>
            {Object.keys(values).length > 0 && (
                <Button variant="link" size="sm" className="text-destructive" onClick={onReset}>
                    {t('table.filters.reset')}
                </Button>
            )}
            {close}
        </div>
    );
}
