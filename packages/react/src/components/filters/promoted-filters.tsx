import type { Filter, FilterValue } from '@halogenhq/core';
import { indicatorOf, isOnOff } from '@halogenhq/core/filters';
import { CheckIcon, ChevronDownIcon, XIcon } from 'lucide-react';
import { QuickFilter } from '@/components/filters/quick-filter';
import type { FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/patterns/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { useTranslator } from '@/lib/i18n';

type Props = Pick<FiltersProps, 'values' | 'labels' | 'forms' | 'optionsUrl' | 'onApply'> & { filters: Filter[] };

// Each applies as it changes, and says what it keeps in place of its chip.
export function PromotedFilters({ filters, values, labels, forms, optionsUrl, onApply }: Props) {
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
                    variant={isOn ? 'secondary' : 'outline'}
                    className="min-w-0 shrink"
                    aria-pressed={isOn}
                    onClick={() => change(filter.name, isOn ? undefined : '1')}
                >
                    {isOn && <CheckIcon aria-hidden="true" />}
                    <span className="truncate">{filter.label}</span>
                </Button>
            );
        }
        const label = value === undefined ? filter.label : indicatorOf(filter, value, labels[filter.name] ?? {}, t);
        return (
            // The hidden input that the filter's select puts after its button would keep the group's rounded end.
            <ButtonGroup
                key={filter.name}
                aria-label={filter.label}
                className="min-w-0 [&>button:last-of-type]:rounded-e-lg!"
            >
                <QuickFilter
                    filter={filter}
                    value={value}
                    onChange={(next) => change(filter.name, next)}
                    labels={labels[filter.name] ?? {}}
                    form={forms?.[filter.name]}
                    optionsUrl={optionsUrl}
                    label={label}
                    trigger={
                        <Button variant="outline" className="max-w-48 min-w-0 shrink">
                            <span className="truncate">{label}</span>
                            <ChevronDownIcon aria-hidden="true" className="text-muted-foreground" />
                        </Button>
                    }
                />
                {value !== undefined && (
                    <Button
                        variant="outline"
                        size="icon"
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
