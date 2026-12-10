import type { CustomPageProps, SharedProps } from '@halogenhq/core';
import { registeredComponent, type Loader } from '@halogenhq/core/registry';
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

/**
 * A host's component by name: the promise of its code, started once, the component once it loads, or `null` when its
 * code fails to load, and what renders, made on first use so that the component keeps its state across renders.
 */
type HostComponentEntry = {
    loading: Promise<void>;
    // oxlint-disable-next-line typescript/no-explicit-any
    loaded?: ComponentType<any> | null;
    // oxlint-disable-next-line typescript/no-explicit-any
    component?: ComponentType<any>;
};
const hostComponents = new Map<string, HostComponentEntry>();

/** The entry of the host's component registered as `name`, which starts its code loading, or `undefined`. */
function hostComponentEntry(name: string): HostComponentEntry | undefined {
    let entry = hostComponents.get(name);
    if (entry) return entry;
    const load = registeredComponent(name) as Loader<ComponentType> | undefined;
    if (!load) return undefined;
    const started: HostComponentEntry = {
        loading: load().then(
            (module) => void (started.loaded = module.default),
            (error: unknown) => {
                console.error(`halogen: the code of the component ${name} failed to load:`, error);
                started.loaded = null;
            },
        ),
    };
    hostComponents.set(name, started);
    return started;
}

/**
 * Loads the code of the host's component registered as `name`, once, which a page's resolve waits for so that the
 * component renders with the page. Nothing when no asset module registers it; the promise settles when the code fails.
 */
export function loadHostComponent(name: string): Promise<void> | undefined {
    return hostComponentEntry(name)?.loading;
}

/**
 * The host's component registered as `name`, or `undefined` when no asset module registers it: the component itself
 * once its code has loaded, or else a lazy component that loads with its first render. When its code fails to load, it
 * renders `broken`, which says so.
 */
export function hostComponent<P>(name: string, broken: ComponentType<P>): ComponentType<P> | undefined {
    const entry = hostComponentEntry(name);
    if (!entry) return undefined;
    entry.component ??=
        entry.loaded !== undefined
            ? (entry.loaded ?? broken)
            : lazy(() => entry.loading.then(() => ({ default: entry.loaded ?? broken })));
    return entry.component;
}
