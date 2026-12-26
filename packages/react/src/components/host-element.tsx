import { bindElement, type HalogenLayoutDetail } from '@halogenhq/core';
import { defineHalogenElement, registeredElement } from '@halogenhq/core/registry';
import { createElement, use, type ReactNode } from 'react';
import { UnknownComponent } from '@/components/host-component';
import { useFormContext } from '@/hooks/use-form-context';

type Props = {
    // The name that the host's asset module registers the element under.
    name: string;
    // As a renderer's component of its kind gets them.
    props: object;
    // A page element's `halogen-layout`, which the page's host passes to the panel's layout.
    onLayout?: (detail: HalogenLayoutDetail) => void;
    // A layout element's children, in its light DOM, each under its slot.
    children?: ReactNode;
};

// Suspends until the element's module defines it. React sets the properties before the element connects, and adds a
// listener for each `on` followed by an event's name.
export function HostElement({ name, props, onLayout, children }: Props) {
    // An element the platform has already, such as a render hook's that the page waited for, renders without suspending.
    // A page's still suspends once: it announces its layout as it connects, which the layout takes only once mounted.
    const element = registeredElement(name);
    const form = useFormContext();
    const isDefined = !onLayout && element !== undefined && customElements.get(element.tag) !== undefined;
    const tag = isDefined ? element.tag : use(defineHalogenElement(name));
    if (!tag) return <UnknownComponent name={name} isBroken={element !== undefined} />;
    const { properties, listeners } = bindElement(tag, props, { form, onLayout });
    const handlers = Object.fromEntries(Object.entries(listeners).map(([event, listener]) => [`on${event}`, listener]));
    return createElement(tag, { ...properties, ...handlers }, children);
}
