import type { FormDataConvertible } from '@inertiajs/core';
import type { Width } from './contract.gen';

// A plugin's field takes the props of a built-in one.
/** @internal */
export type FieldProps<C> = {
    component: C;
    value: FormDataConvertible;
    onChange: (value: FormDataConvertible) => void;
    onBlur?: () => void;
    id: string;
    ariaDescribedBy?: string;
    error?: string;
    disabled: boolean;
};

export type BreadcrumbItem = { title: string; href?: string };

// The title names the browser's tab and heads the page unless the page has a heading of its own. The renderer draws the
// description, the header's actions and the filters under them as its `Node`. The filters' key isn't `filters`, which a
// list's or a dashboard's own props hold and Inertia hands its persistent layout beside these.
export type LayoutProps<Node = unknown> = {
    title: string;
    heading?: string;
    description?: string | Node;
    breadcrumbs?: BreadcrumbItem[];
    actions?: Node;
    // Whether a phone keeps the actions in a bar at the bottom of its window rather than beside the title.
    docksActions?: boolean;
    headerFilters?: Node;
    maxContentWidth?: Width | null;
    // Whether the page goes on to 96rem, as a dashboard and a list do, unless the host sets a width.
    isWide?: boolean;
    // The width of the form that the page is, which its header shares.
    formWidth?: Width;
};

// Inertia keeps a once prop, such as a resource page's `resource`, from the visit that sent it, so the page has it
// though a later visit leaves it out.
/** @internal */
export type WithOnceProps<P, K extends keyof P> = P & { [Key in K]-?: NonNullable<P[Key]> };
