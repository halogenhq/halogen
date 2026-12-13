import { FilterIcon, XIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export interface FilterChip {
    key: string;
    label: string;
    onRemove: () => void;
}

export function FilterTrigger({
    count,
    chips = [],
    onReset,
    open,
    onOpenChange,
    className,
    children,
}: {
    count: number;
    chips?: FilterChip[];
    onReset?: () => void;
    // For a form that closes once it applies its filters.
    open?: boolean;
    onOpenChange?: (open: boolean) => void;
    className?: string;
    children: ReactNode;
}) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const label = t('table.filters.label');
    return (
        <div className={cn('flex min-w-0 flex-col gap-2', className)}>
            <Popover presentation={phone ? 'sheet' : 'popover'} open={open} onOpenChange={onOpenChange}>
                <PopoverTrigger
                    render={<Button variant="outline" className={cn('h-control self-start', controlSurface)} />}
                >
                    <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} aria-hidden="true" />
                    {label}
                    {/* Named "Filters 2", its label and its count as they show (WCAG 2.5.3); the flex layout drops
                        the space. */}
                    {count > 0 && (
                        <>
                            {' '}
                            <span className="filter-count">{count}</span>
                        </>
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
