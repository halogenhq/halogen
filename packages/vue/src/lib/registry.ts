import { reportFailure, type CustomPageProps, type SharedProps } from '@halogenhq/core';
import { registeredComponent, type Loader } from '@halogenhq/core/registry';
import { defineAsyncComponent, markRaw, type Component, type InjectionKey } from 'vue';
import type { LayoutProps } from '@/types';

// Like Halogen's own pages, it may pass the panel's layout its title, breadcrumbs and header actions through its
// `layout` option. The header actions that the server gives the page follow its own.
export type CustomPage<P = unknown> = Component<CustomPageProps<P>> & {
    layout?: (props: CustomPageProps<P> & SharedProps) => LayoutProps;
};

// Loads again what failed of a component's code, which `HostBoundary` provides.
export const RETRY_HOST_PART: InjectionKey<() => void> = Symbol('halogen-retry');

// `loaded` is `null` when the code fails to load, and `component` is made on first use, so that it keeps its state
// across renders.
type HostComponentEntry = {
    loading: Promise<void>;
    loaded?: Component | null;
    component?: Component;
};
const hostComponents = new Map<string, HostComponentEntry>();

// Starts the component's code loading.
function hostComponentEntry(name: string): HostComponentEntry | undefined {
    let entry = hostComponents.get(name);
    if (entry) return entry;
    const load = registeredComponent(name) as Loader<Component> | undefined;
    if (!load) return undefined;
    const started: HostComponentEntry = {
        loading: load().then(
            (module) => void (started.loaded = markRaw(module.default)),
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
    return hostComponentEntry(name)?.loading;
}

// The component itself once its code has loaded, or else an async one that loads with its first render, and renders
// `broken` when its code fails to load.
export function hostComponent(name: string, broken: Component): Component | undefined {
    const entry = hostComponentEntry(name);
    if (!entry) return undefined;
    entry.component ??=
        entry.loaded !== undefined
            ? (entry.loaded ?? broken)
            : markRaw(defineAsyncComponent(() => entry.loading.then(() => entry.loaded ?? broken)));
    return entry.component;
}
