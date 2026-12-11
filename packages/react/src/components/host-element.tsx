import { HALOGEN_CHANGE, HALOGEN_LAYOUT, type HalogenLayoutDetail } from '@halogenhq/core';
import { defineHalogenElement, registeredElement } from '@halogenhq/core/registry';
import { createElement, use, type ReactNode } from 'react';
import { UnknownComponent } from '@/components/host-component';

type Props = {
    /** The name that the host's asset module registers the element under (`registerHalogenElement`). */
    name: string;
    /** The component's props, as a renderer's component of its kind gets them. */
    props: object;
    /** Takes a page element's `halogen-layout`, which a page's host passes to the panel's layout. */
    onLayout?: (detail: HalogenLayoutDetail) => void;
    /** A layout element's children, in its light DOM, each under its slot. */
    children?: ReactNode;
};

/**
 * The host's custom element registered as `name`, which suspends until its module defines it, or a notice when the
 * module fails or defines no such tag. React 19 sets the props as the element's properties before it connects, and in
 * place on each render: a field's `id` as `controlId` and a page's `title` as `pageTitle`, since the element has
 * properties of those names already, and a field's `ariaDescribedBy` as `describedBy`, which React's ARIA check would
 * otherwise reject as a misspelt attribute. A field's `onChange` takes `halogen-change`'s value, and its `onBlur` the native
 * `focusout`, which React's `onBlur` listens to.
 */
export function HostElement({ name, props, onLayout, children }: Props) {
    // An element the platform has already, such as a render hook's that the page waited for, renders without suspending.
    // A page's still suspends once: it announces its layout as it connects, which the layout takes only once mounted.
    const element = registeredElement(name);
    const isDefined = !onLayout && element !== undefined && customElements.get(element.tag) !== undefined;
    const tag = isDefined ? element.tag : use(defineHalogenElement(name));
    if (!tag) return <UnknownComponent name={name} />;
    const { id, title, ariaDescribedBy, onChange, onBlur, ...properties } = props as Record<string, unknown>;
    return createElement(
        tag,
        {
            ...properties,
            ...(id !== undefined && { controlId: id }),
            ...(ariaDescribedBy !== undefined && { describedBy: ariaDescribedBy }),
            ...(title !== undefined && { pageTitle: title }),
            ...(typeof onChange === 'function' && {
                [`on${HALOGEN_CHANGE}`]: (event: Event) => onChange((event as CustomEvent).detail),
            }),
            ...(typeof onBlur === 'function' && { onBlur }),
            ...(onLayout && {
                [`on${HALOGEN_LAYOUT}`]: (event: Event) => onLayout((event as CustomEvent<HalogenLayoutDetail>).detail),
            }),
        },
        children,
    );
}
