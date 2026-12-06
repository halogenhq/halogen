import { indicatorOf, type Filter, type FilterValue } from '@halogenhq/core';
import { XIcon } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import type { FilterLabels } from '@/hooks/use-filter-labels';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    onRemove: (name: string) => void;
    onReset: () => void;
};

/** A chip for each filter that filters the table, which removes it, and a Reset that removes them all. */
export function FilterIndicators({ filters, values, labels, onRemove, onReset }: Props) {
    const t = useTranslator();
    const active = filters.filter((filter) => values[filter.name] !== undefined);
    if (!active.length) return null;

    return (
        <div className="flex flex-wrap items-center gap-2">
            {active.map((filter) => {
                const indicator = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
                return (
                    <Badge key={filter.name} variant="secondary" className="h-6 gap-1 pe-0.5">
                        {indicator}
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            className="size-5"
                            aria-label={t('table.filters.remove', { indicator })}
                            onClick={() => onRemove(filter.name)}
                        >
                            <XIcon />
                        </Button>
                    </Badge>
                );
            })}
            <Button variant="link" size="sm" className="h-6 px-1" onClick={onReset}>
                {t('table.filters.reset')}
            </Button>
        </div>
    );
}
