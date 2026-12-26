import { reportFailure, type CustomPageProps, type SharedProps } from '@halogenhq/core';
import { registeredComponent, type Loader } from '@halogenhq/core/registry';
import type { Component } from 'svelte';
import type { LayoutProps } from '@/types';

// The module of a host's page. Like Halogen's own pages, it may pass the panel's layout its title, breadcrumbs and header
// actions through the `layout` that it exports. The header actions that the server gives the page follow its own.
export type CustomPage<P = unknown> = {
    default: Component<CustomPageProps<P>>;
    layout?: (props: CustomPageProps<P> & SharedProps) => LayoutProps;
};

// Loads again what failed of a component's code, which `HostBoundary` provides.
export const RETRY_HOST_PART = Symbol('halogen-retry');

// `loaded` is `null` when the code fails to load.
type HostComponentEntry = {
    loading: Promise<void>;
    loaded?: Component<any> | null;
};
const hostComponents = new Map<string, HostComponentEntry>();

// Starts the component's code loading. There is none when no asset module registers the name.
export function hostComponent(name: string): HostComponentEntry | undefined {
    let entry = hostComponents.get(name);
    if (entry) return entry;
    const load = registeredComponent(name) as Loader<Component> | undefined;
    if (!load) return undefined;
    const started: HostComponentEntry = {
        loading: load().then(
            (module) => void (started.loaded = module.default),
            (cause: unknown) => {
                reportFailure(new Error(`halogen: the code of the component ${name} failed to load`, { cause }));
                started.loaded = null;
            },
        ),
    };
    hostComponents.set(name, started);
    return started;
}

export function forgetFailedComponent(name: string) {
    if (hostComponents.get(name)?.loaded === null) hostComponents.delete(name);
}

// A page's resolve waits for it, so that the component renders with the page. The promise settles when the code fails
// too, and there is none when no asset module registers the name.
export function loadHostComponent(name: string): Promise<void> | undefined {
    return hostComponent(name)?.loading;
}
