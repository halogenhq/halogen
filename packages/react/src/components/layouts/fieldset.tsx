import type { Fieldset } from '@halogenhq/core';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { FieldLegend, FieldSet } from '@/components/ui/field';

/** The fieldset's components under its legend, in a border unless it isn't `contained`. */
export function FieldsetLayout({ component, children }: { component: Fieldset; children: ReactNode }) {
    const contained = component.contained ?? true;
    return (
        <FieldSet className={cn('min-w-0 gap-3', contained && 'rounded-lg border px-4 pt-1 pb-4')}>
            <FieldLegend variant="label" className={cn('mb-0', contained && 'px-1')}>
                {component.label}
            </FieldLegend>
            {children}
        </FieldSet>
    );
}
