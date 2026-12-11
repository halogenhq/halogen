import type { FormDataConvertible, PageProps } from '@inertiajs/core';
import type { Flash, SharedProps, Width } from './contract.gen';

/**
 * The props of a built-in field, which a plugin's field also takes: its built-in's props, its value in the form store
 * and the `onChange` that writes it, the id of its control, the ids that describe the control (its helper text and its
 * error), its error, and whether conditions disable it.
 */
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

/**
 * What a page passes to its persistent layout: its title, which names the browser's tab and heads the page unless it
 * has a heading of its own, the line under the heading, its breadcrumbs, the header actions that the renderer draws as
 * its `Node`, and how wide the content is at most, when the resource or the page sets its own width.
 */
export type LayoutProps<Node = unknown> = {
    title: string;
    heading?: string;
    description?: string;
    breadcrumbs?: BreadcrumbItem[];
    actions?: Node;
    maxContentWidth?: Width | null;
};

// Every page's props are the shared ones and its own, so the shared props stand for any page's as Inertia's `PageProps`.
/**
 * A page's props as the browser holds them. Inertia keeps a once prop, such as a resource page's `resource`, from the
 * visit that sent it, so the page has it though a later visit, which the contract describes, leaves it out.
 */
export type WithOnceProps<P, K extends keyof P> = P & { [Key in K]-?: NonNullable<P[Key]> };

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedProps & PageProps;
        layoutProps: LayoutProps;
    }
}
