import type { FilterOf } from '@halogenhq/core/filters';
import type { CheckedState } from '@ui-sdk/react/checkbox';
import { useId } from 'react';
import type { FilterProps } from '@/components/filters/filter-select';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';

// At the height of the controls it lines up with.
export function QueryFilter({ filter, value, onChange }: FilterProps<FilterOf<'QueryFilter'>>) {
    const id = useId();
    const on = value === '1' || value === 'true';
    const change = (checked: CheckedState) => onChange(checked === true ? '1' : undefined);
    return (
        <div className="choice-row flex h-8 items-center gap-2">
            {filter.toggle === true ? (
                <Switch id={id} checked={on} onCheckedChange={change} />
            ) : (
                <Checkbox id={id} checked={on} onCheckedChange={change} />
            )}
            <Label htmlFor={id}>{filter.label}</Label>
        </div>
    );
}
