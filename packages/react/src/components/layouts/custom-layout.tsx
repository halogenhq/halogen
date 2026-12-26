import { layoutSlot, type CustomLayout, type CustomLayoutProps } from '@halogenhq/core';
import { registeredElement } from '@halogenhq/core/registry';
import type { ReactNode } from 'react';
import { AfterModuleOf, HostBoundary, HostComponent } from '@/components/host-component';
import { HostElement } from '@/components/host-element';
import { Suspense } from '@/components/suspense';
import { useIsHydrated } from '@/hooks/use-hydrated';

// A host's layout, whose asset module registers its component. `slots` holds its children in their order, which a
// custom element takes in its light DOM under the slots that its `slotNames` names.
export function CustomLayoutView({ component, slots }: { component: CustomLayout; slots: ReactNode[] }) {
    if (!useIsHydrated()) {
        return (
            <HostComponent<CustomLayoutProps<unknown, ReactNode>>
                name={component.component}
                props={{ component, props: component.props, slots }}
            />
        );
    }
    return (
        <HostBoundary name={component.component}>
            <AfterModuleOf name={component.component} fallback={null}>
                <RegisteredLayout component={component} slots={slots} />
            </AfterModuleOf>
        </HostBoundary>
    );
}

function RegisteredLayout({ component, slots }: { component: CustomLayout; slots: ReactNode[] }) {
    if (registeredElement(component.component)) {
        const slotNames = slots.map((_, index) => layoutSlot(index));
        return (
            <Suspense fallback={null}>
                <HostElement name={component.component} props={{ component, props: component.props, slotNames }}>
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
        <HostComponent<CustomLayoutProps<unknown, ReactNode>>
            name={component.component}
            props={{ component, props: component.props, slots }}
        />
    );
}
