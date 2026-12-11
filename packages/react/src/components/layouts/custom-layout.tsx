import { layoutSlot, type CustomLayout, type CustomLayoutProps } from '@halogenhq/core';
import { registeredElement } from '@halogenhq/core/registry';
import type { ReactNode } from 'react';
import { HostComponent } from '@/components/host-component';
import { HostElement } from '@/components/host-element';
import { Suspense } from '@/components/suspense';

/**
 * A host's layout (`halogen::custom::CustomLayout`): the component that its asset module registers, with the components
 * it holds as its `slots`, which the form or the infolist renders in their order. A custom element takes each in its
 * light DOM under the slot that its `slotNames` names, which its shadow root places.
 */
export function CustomLayoutView({ component, slots }: { component: CustomLayout; slots: ReactNode[] }) {
    if (registeredElement(component.component)) {
        const slotNames = slots.map((_, index) => layoutSlot(index));
        return (
            <Suspense fallback={null}>
                <HostElement name={component.component} props={{ component, slotNames }}>
                    {slots.map((slot, index) => (
                        <div key={slotNames[index]} slot={slotNames[index]} className="min-w-0">
                            {slot}
                        </div>
                    ))}
                </HostElement>
            </Suspense>
        );
    }
    return (
        <HostComponent<CustomLayoutProps<unknown, ReactNode>> name={component.component} props={{ component, slots }} />
    );
}
