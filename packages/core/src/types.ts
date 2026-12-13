import type { FormDataConvertible, PageProps } from '@inertiajs/core';
import type { Flash, SharedProps, Width } from './contract.gen';

// A plugin's field takes the props of a built-in one.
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
// header's actions and the filters under them as its `Node`. The filters' key isn't `filters`, which a list's or a
// dashboard's own props hold and Inertia hands its persistent layout beside these.
export type LayoutProps<Node = unknown> = {
    title: string;
    heading?: string;
    description?: string;
    breadcrumbs?: BreadcrumbItem[];
    actions?: Node;
    headerFilters?: Node;
    maxContentWidth?: Width | null;
};

// Every page's props are the shared ones and its own, so the shared props stand for any page's as Inertia's `PageProps`.
// Inertia keeps a once prop, such as a resource page's `resource`, from the visit that sent it, so the page has it
// though a later visit leaves it out.
export type WithOnceProps<P, K extends keyof P> = P & { [Key in K]-?: NonNullable<P[Key]> };

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedProps & PageProps;
        layoutProps: LayoutProps;
    }
}
