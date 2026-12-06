import type {
    CustomColumnProps,
    CustomEntryProps,
    CustomFieldProps,
    CustomPageProps,
    CustomWidgetProps,
    RenderHookProps,
} from './custom';
import type { BreadcrumbItem } from './types';

// The contract of a host's component written as a custom element (`registerHalogenElement`), which every renderer
// hosts the same way. The renderer sets the component's props as properties of the element, before it connects and
// again in place on each render, so the element defines a property, such as a setter that renders again, for each prop
// it reads. The element renders into its light DOM, where the panel's label and descriptions can name its control and
// the theme's utilities style it. The platform's `connectedCallback` and `disconnectedCallback` are its mount and
// unmount. Three props take other names than a renderer's component gets: a field's `id` is `controlId` and a page's
// `title` is `pageTitle`, since the element has properties of those names already, and a field's `ariaDescribedBy` is
// `describedBy`, since a renderer may reject a camelCase `aria` prop as a misspelt ARIA attribute.

/** The event that a field element dispatches, bubbling, with its value as `detail`, which the form writes. */
export const HALOGEN_CHANGE = 'halogen-change';

/** The event that a page element may dispatch with its title and breadcrumbs, which the panel's layout shows. */
export const HALOGEN_LAYOUT = 'halogen-layout';

/**
 * A field's control: the field's schema, its value, the id that its label names, as `controlId`, the ids that describe
 * it, as `describedBy`, its error and whether it is disabled. It dispatches `halogen-change` with a value, and the
 * panel marks it touched on the native `focusout`. The panel renders the label, the helper text and the error around
 * it.
 */
export type HalogenFieldElement<P = unknown> = HTMLElement &
    Omit<CustomFieldProps<P>, 'id' | 'ariaDescribedBy' | 'onChange' | 'onBlur'> & {
        controlId: string;
        describedBy: CustomFieldProps<P>['ariaDescribedBy'];
    };

/** A table cell: its column's schema, the record's value and the record. */
export type HalogenColumnElement<P = unknown> = HTMLElement & CustomColumnProps<P>;

/** An entry: its schema and the record's value. The panel renders its label around it. */
export type HalogenEntryElement<P = unknown> = HTMLElement & CustomEntryProps<P>;

/** A widget: its schema, and its `CustomWidget`'s props as `data`. */
export type HalogenWidgetElement<P = unknown> = HTMLElement & CustomWidgetProps<P>;

/** A render hook's component: its `HookComponent`'s props as `props`. */
export type HalogenHookElement<P = unknown> = HTMLElement & RenderHookProps<P>;

/**
 * A custom page's content: its title, as `pageTitle`, its content's width and its `Props`. The panel's layout draws its
 * header, with the header actions that the server gives the page, which the element doesn't receive; the element may
 * dispatch `halogen-layout` to change the title and breadcrumbs.
 */
export type HalogenPageElement<P = unknown> = HTMLElement &
    Omit<CustomPageProps<P>, 'title' | 'headerActions'> & { pageTitle: CustomPageProps<P>['title'] };

/** The `detail` of a page element's `halogen-layout` event. */
export type HalogenLayoutDetail = { title?: string; breadcrumbs?: BreadcrumbItem[] };
