import { cn } from 'cn';
import { FilterIcon, XIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/components/patterns/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

/** An active filter, shown as a chip that removes it. */
export interface FilterChip {
    key: string;
    label: string;
    onRemove: () => void;
}

/**
 * Filters behind one button that counts the active ones, a list's or a dashboard's: a popover from `sm` up and a bottom
 * sheet below it, with the active filters as removable chips under the toolbar.
 */
export function FilterTrigger({
    count,
    chips = [],
    onReset,
    open,
    onOpenChange,
    className,
    children,
}: {
    /** How many filters are active. */
    count: number;
    chips?: FilterChip[];
    onReset?: () => void;
    /** Whether the filters' form is open, for a form that closes once it applies its filters. */
    open?: boolean;
    onOpenChange?: (open: boolean) => void;
    className?: string;
    /** The filters' form. */
    children: ReactNode;
}) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const label = t('table.filters.label');
    return (
        <div className={cn('flex min-w-0 flex-col gap-2', className)}>
            <Popover presentation={phone ? 'sheet' : 'popover'} open={open} onOpenChange={onOpenChange}>
                <PopoverTrigger
                    render={<Button variant="outline" className="self-start" />}
                    aria-label={count ? t('table.filters.count', { count }) : label}
                >
                    <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} aria-hidden="true" />
                    {label}
                    {count > 0 && (
                        <span className="filter-count" aria-hidden="true">
                            {count}
                        </span>
                    )}
                </PopoverTrigger>
                <PopoverContent align="start" className="responsive-dialog w-80">
                    <div className="flex items-center justify-between gap-2">
                        <PopoverTitle>{label}</PopoverTitle>
                        {onReset && count > 0 && (
                            <Button variant="ghost" size="sm" onClick={onReset}>
                                {t('table.filters.reset')}
                            </Button>
                        )}
                    </div>
                    {children}
                </PopoverContent>
            </Popover>
            {chips.length > 0 && (
                <ul className="filter-chips" aria-label={t('table.filters.label')}>
                    {chips.map((chip) => (
                        <li key={chip.key} className="filter-chip">
                            <span data-filter-chip-label="">{chip.label}</span>
                            <Button
                                variant="ghost"
                                size="icon-xs"
                                className="relative hit-area"
                                aria-label={t('table.filters.remove', { indicator: chip.label })}
                                onClick={chip.onRemove}
                            >
                                <XIcon aria-hidden="true" />
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
