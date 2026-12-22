import type { Filter, FilterValue } from '@halogenhq/core';
import { indicatorOf, isOnOff } from '@halogenhq/core/filters';
import { ChevronDownIcon, XIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { QuickFilter } from '@/components/filters/quick-filter';
import type { FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = Pick<FiltersProps, 'values' | 'labels' | 'optionsUrl' | 'onApply'> & { filters: Filter[] };

// Each applies as it changes, and says what it keeps in place of its chip.
export function PromotedFilters({ filters, values, labels, optionsUrl, onApply }: Props) {
    const t = useTranslator();
    const change = (name: string, value: FilterValue | undefined) => {
        const { [name]: _, ...rest } = values;
        onApply(value === undefined ? rest : { ...rest, [name]: value });
    };
    return filters.map((filter) => {
        const value = values[filter.name];
        if (isOnOff(filter)) {
            const isOn = value !== undefined;
            return (
                <Button
                    key={filter.name}
                    variant="outline"
                    className={cn(
                        'h-control min-w-0 shrink aria-pressed:selected-segment aria-pressed:bg-muted dark:aria-pressed:bg-input/50',
                        controlSurface,
                    )}
                    aria-pressed={isOn}
                    onClick={() => change(filter.name, isOn ? undefined : '1')}
                >
                    <span className="truncate">{filter.label}</span>
                </Button>
            );
        }
        const label = value === undefined ? filter.label : indicatorOf(filter, value, labels[filter.name] ?? {}, t);
        return (
            <ButtonGroup key={filter.name} aria-label={filter.label} className="min-w-0">
                <QuickFilter
                    filter={filter}
                    value={value}
                    onChange={(next) => change(filter.name, next)}
                    labels={labels[filter.name] ?? {}}
                    optionsUrl={optionsUrl}
                    label={label}
                    trigger={
                        <Button variant="outline" className={cn('h-control max-w-48 min-w-0 shrink', controlSurface)}>
                            <span className="truncate">{label}</span>
                            <ChevronDownIcon aria-hidden="true" className="text-muted-foreground" />
                        </Button>
                    }
                />
                {value !== undefined && (
                    <Button
                        variant="outline"
                        className={cn('h-control w-control px-0', controlSurface)}
                        aria-label={t('table.filters.remove', { indicator: label })}
                        onClick={(event) => {
                            event.currentTarget.parentElement?.querySelector('button')?.focus();
                            change(filter.name, undefined);
                        }}
                    >
                        <XIcon aria-hidden="true" />
                    </Button>
                )}
            </ButtonGroup>
        );
    });
}
