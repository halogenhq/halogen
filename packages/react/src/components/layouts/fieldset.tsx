import type { Fieldset } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';

// Without its border, a fieldset's legend reads as a heading, so the group still shows where it starts. A legend is no
// item of the fieldset's gap, so its own margin sets it off the first field. WebKit stretches it across the flex column,
// which takes the border's whole top edge.
export function FieldsetLayout({ component, children }: { component: Fieldset; children: ReactNode }) {
    const contained = component.contained ?? true;
    return (
        <FieldSet className={cn('min-w-0 gap-3', contained && 'rounded-lg border px-4 pt-1 pb-4')}>
            <FieldLegend
                variant={contained ? 'label' : 'legend'}
                className={cn('w-fit', contained ? 'mb-0 px-1' : 'mb-3')}
            >
                {component.label}
            </FieldLegend>
            {children}
        </FieldSet>
    );
}
