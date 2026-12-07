import type { CustomPageProps, SharedProps } from '@halogenhq/core';
import { registeredComponent } from '@halogenhq/core/registry';
import { lazy, type ComponentType } from 'react';
import type { LayoutProps } from '@/types';

/**
 * A host's page component. Like Halogen's own pages, it may pass the panel's layout its title, breadcrumbs and header
 * actions through its `layout` property, which defaults to the page's title and content width. The header actions that
 * the server gives the page follow its own.
 */
export type CustomPage<P = unknown> = ComponentType<CustomPageProps<P>> & {
    layout?: (props: CustomPageProps<P> & SharedProps) => LayoutProps;
};

// One lazy component per name, made on first use, so that the component keeps its state across renders.
// oxlint-disable-next-line typescript/no-explicit-any
const lazyComponents = new Map<string, ComponentType<any>>();

/**
 * The host's component registered as `name` in core's registry, as a lazy component that loads with its first render,
 * or `undefined` when no asset module registers it. When its code fails to load, it renders `broken`, which says so.
 */
export function hostComponent<P>(name: string, broken: ComponentType<P>): ComponentType<P> | undefined {
    let component = lazyComponents.get(name);
    if (!component) {
        const load = registeredComponent(name) as (() => Promise<{ default: ComponentType<P> }>) | undefined;
        if (!load) return undefined;
        component = lazy(() =>
            load().catch((error: unknown) => {
                console.error(`halogen: the code of the component ${name} failed to load:`, error);
                return { default: broken };
            }),
        );
        lazyComponents.set(name, component);
    }
    return component;
}
