import type { Fieldset } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';

/**
 * The fieldset's components under its legend: in a border, under a label-sized legend, unless it isn't `contained`,
 * where the legend reads as a heading, so that the group still shows where it starts without its border.
 */
export function FieldsetLayout({ component, children }: { component: Fieldset; children: ReactNode }) {
    const contained = component.contained ?? true;
    return (
        <FieldSet className={cn('min-w-0 gap-3', contained && 'rounded-lg border px-4 pt-1 pb-4')}>
            <FieldLegend variant={contained ? 'label' : 'legend'} className={cn('mb-0', contained && 'px-1')}>
                {component.label}
            </FieldLegend>
            {children}
        </FieldSet>
    );
}
