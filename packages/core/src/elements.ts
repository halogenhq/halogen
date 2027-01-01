import { router, type FormDataConvertible } from '@inertiajs/core';
import type { SharedProps } from './contract.gen';
import type {
    CustomColumnProps,
    CustomEntryProps,
    CustomFieldProps,
    CustomFilterProps,
    CustomLayoutProps,
    CustomPageProps,
    CustomWidgetProps,
    RenderHookProps,
} from './custom';
import { takesForm, type HostForm } from './host-form';
import type { BreadcrumbItem } from './types';
import { isPanelUrl } from './url';

// The contract of a host's component written as a custom element (`registerHalogenElement`), which every renderer
// hosts the same way. The renderer sets the component's props as properties of the element, before it connects and
// again in place on each render, so the element defines a property, such as a setter that renders again, for each prop
// it reads. The element renders into its light DOM, where the panel's label and descriptions can name its control and
// the theme's utilities style it. The platform's `connectedCallback` and `disconnectedCallback` are its mount and
// unmount. A page's `title` is `pageTitle`, since the element has a property of that name already.

// A field or filter element dispatches it, bubbling, with its value as `detail`.
export const HALOGEN_CHANGE = 'halogen-change';

// A page element may dispatch it with its title and breadcrumbs, which the panel's layout shows.
export const HALOGEN_LAYOUT = 'halogen-layout';

// Any element may dispatch it, bubbling, with the URL of a page of the panel, which opens as a link's does: without loading
// the panel again, and after the question about unsaved changes.
export const HALOGEN_VISIT = 'halogen-visit';

export type HalogenVisitDetail = { url: string };

// The renderer listens before its app, whose first page fires `navigate` too. A URL outside the panel is the element's
// mistake, or a text that it took for one, such as a scanned code's.
/** @internal */
export function followElementVisits(): () => void {
    let panelPath: string | undefined;
    const stopNavigating = router.on('navigate', ({ detail: { page } }) => {
        panelPath = (page.props as Partial<SharedProps>).panel?.path;
    });
    const visit = (event: Event) => {
        const { url } = (event as CustomEvent<HalogenVisitDetail>).detail;
        if (panelPath === undefined || !isPanelUrl(url, panelPath)) {
            throw new Error(`halogen: ${HALOGEN_VISIT} opens a page of the panel, and ${url} is none`);
        }
        router.visit(url);
    };
    document.addEventListener(HALOGEN_VISIT, visit);
    return () => {
        stopNavigating();
        document.removeEventListener(HALOGEN_VISIT, visit);
    };
}

// Every element inside a form gets it, and again when its item moves in its list. It is optional since the same element may
// show outside one, and since one whose `form` can't be set doesn't get it.
type InForm = { form?: HostForm };

// The panel marks the field touched on the native `focusout`, and renders the label, the helper text and the error
// around it.
export type HalogenFieldElement<P = unknown, V = FormDataConvertible> = HTMLElement &
    InForm &
    Omit<CustomFieldProps<P, V>, 'onChange' | 'onBlur'>;

export type HalogenColumnElement<P = unknown, V = unknown> = HTMLElement & CustomColumnProps<P, V>;

// The panel renders the entry's label around it.
export type HalogenEntryElement<P = unknown, V = unknown> = HTMLElement & InForm & CustomEntryProps<P, V>;

// It dispatches `halogen-change` with the filter's next value, an object of its fields, or `undefined` to clear it.
export type HalogenFilterElement<P = unknown> = HTMLElement & Omit<CustomFilterProps<P>, 'onChange'>;

// The panel renders each child in the element's light DOM with its `slot` attribute, where the theme's utilities style
// it, and the element places them with a `<slot name>` each in its shadow root.
export type HalogenLayoutElement<P = unknown> = HTMLElement &
    InForm &
    Omit<CustomLayoutProps<P>, 'slots'> & { slotNames: string[] };

/** @internal */
export function layoutSlot(index: number): string {
    return `child-${index}`;
}

export type HalogenWidgetElement<P = unknown> = HTMLElement & CustomWidgetProps<P>;

export type HalogenHookElement<P = unknown> = HTMLElement & InForm & RenderHookProps<P>;

// The panel's layout draws the page's header and its actions, which the element doesn't receive.
export type HalogenPageElement<P = unknown> = HTMLElement &
    Omit<CustomPageProps<P>, 'title' | 'headerActions' | 'actionStates' | 'actionBadges'> & {
        pageTitle: CustomPageProps<P>['title'];
    };

export type HalogenLayoutDetail = { title?: string; breadcrumbs?: BreadcrumbItem[] };

// What a renderer sets on the element of `tag` for the props of a renderer's component of its kind: its properties, under
// the names that an element takes, and its listeners by the event's name.
/** @internal */
export function bindElement(
    tag: string,
    props: object,
    { form, onLayout }: { form?: HostForm; onLayout?: (detail: HalogenLayoutDetail) => void } = {},
) {
    const { title, onChange, onBlur, ...properties } = props as Record<string, unknown>;
    if (title !== undefined) properties.pageTitle = title;
    if (form && takesForm(tag)) properties.form = form;
    const listeners: Record<string, (event: Event) => void> = {};
    if (typeof onChange === 'function') {
        listeners[HALOGEN_CHANGE] = (event) => onChange((event as CustomEvent).detail);
    }
    if (typeof onBlur === 'function') listeners.focusout = () => onBlur();
    if (onLayout) {
        listeners[HALOGEN_LAYOUT] = (event) => onLayout((event as CustomEvent<HalogenLayoutDetail>).detail);
    }
    return { properties, listeners };
}
