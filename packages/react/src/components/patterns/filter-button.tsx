import { focusList, focusNeighbour } from '@halogenhq/core/table';
import { FilterIcon, XIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { Badge, badgeVariants } from '@/components/ui/badge';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The button that opens a list's or a dashboard's filters, with the count of the active ones.
export function FilterButton({ count, className, ...props }: ComponentProps<typeof Button> & { count: number }) {
    const t = useTranslator();
    return (
        <Button
            variant="outline"
            className={cn(
                count === 0 &&
                    '@max-sm/list:w-8 @max-sm/list:px-0 max-sm:in-data-[slot=page-actions]:aspect-square max-sm:in-data-[slot=page-actions]:px-0',
                className,
            )}
            {...props}
        >
            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} aria-hidden="true" />
            {/* A phone keeps the funnel and the count, whose room the list's search or the page's title takes. */}
            <span className="@max-sm/list:sr-only max-sm:in-data-[slot=page-actions]:sr-only">
                {t('table.filters.label')}
            </span>
            {/* Named "Filters 2", its label and its count as they show (WCAG 2.5.3); the flex layout drops the space. */}
            {count > 0 && (
                <>
                    {' '}
                    <Badge variant="secondary">{count}</Badge>
                </>
            )}
        </Button>
    );
}

// The next chip, or the one before it, takes the focus of one that goes, and the list the last one's.
function passFocus(remove: HTMLElement) {
    if (!focusNeighbour(remove, '[data-filter-chip-remove]'))
        focusList(remove.closest<HTMLElement>('[data-halogen-table]'));
}

export interface FilterChip {
    key: string;
    label: string;
    // A button that opens what the chip says, in the label's place.
    editor?: ReactNode;
    // Removes what the chip says, or `null` for a chip that stays, as a fixed filter's.
    onRemove?: (() => void) | null;
    className?: string;
}

// The indicators of the active filters, a chip each, whose button removes it, with `children` after them, such as a
// Reset that removes them all.
export function FilterChips({
    chips,
    className,
    children,
}: {
    chips: FilterChip[];
    className?: string;
    children?: ReactNode;
}) {
    const t = useTranslator();
    const list = (
        <ul
            className="flex min-w-0 flex-wrap items-center gap-1.5 pointer-coarse:gap-y-2"
            aria-label={t('table.filters.label')}
        >
            {chips.map((chip) => (
                <li
                    key={chip.key}
                    className={cn(
                        badgeVariants({ variant: 'outline' }),
                        'relative h-6 max-w-full justify-start overflow-visible pe-0.5 pointer-coarse:h-9',
                        chip.className,
                    )}
                >
                    {chip.editor ?? <span className="min-w-0 truncate">{chip.label}</span>}
                    {chip.onRemove && (
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            className="size-5 rounded-full"
                            aria-label={t('table.filters.remove', { indicator: chip.label })}
                            data-filter-chip-remove=""
                            onClick={(event) => {
                                passFocus(event.currentTarget);
                                chip.onRemove?.();
                            }}
                        >
                            <XIcon aria-hidden="true" />
                        </Button>
                    )}
                </li>
            ))}
        </ul>
    );
    if (!children) return list;
    return (
        <div className={cn('flex flex-wrap items-center gap-2', className)}>
            {list}
            {children}
        </div>
    );
}
