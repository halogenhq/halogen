import { isBuiltin } from './components';

/**
 * The host's own components, pages and icons, which the host's asset modules (`Panel::asset_module`) register by the
 * names that the server's `CustomField`, `CustomColumn`, `CustomEntry`, `CustomWidget`, `HookComponent`, `CustomPage`
 * and `Icon::custom` give them. The renderer looks a component up here before it falls back to `UnknownComponent`. An
 * asset module imports the register functions from `@halogenhq/core/registry`, which the page's import map resolves to
 * the panel's own copy of this module, so that it fills the panel's registry. Its registrations import nothing of a
 * framework, so that they read the same whatever renders the panel.
 */

/** Loads a host's component or page, as in `() => import('./map-picker')`, so that it loads on its first use. */
export type Loader<C = unknown> = () => Promise<{ default: C }>;

/**
 * An icon as lucide describes one, the format of `lucide-static`'s `icon-nodes.json`: the elements that the icon's
 * `<svg>` holds, each its tag and its attributes, drawn on lucide's 24 by 24 grid, which every lucide package draws.
 */
export type IconNode = [tag: string, attributes: Record<string, string | number>][];

const components = new Map<string, Loader>();
const pages = new Map<string, Loader>();
const icons = new Map<string, IconNode>();

/**
 * Registers the loader of the component that renders the server's custom field, column, entry, widget or render hook
 * whose `COMPONENT` is `name`. The renderer loads it the first time a page shows it.
 *
 * @throws when `name` is a built-in's, or is registered already.
 */
export function registerHalogenComponent<C>(name: string, load: Loader<C>): void {
    if (isBuiltin({ component: name }) || components.has(name)) {
        throw new Error(`The Halogen component ${name} is registered already`);
    }
    components.set(name, load);
}

/**
 * Registers the loader of the page component of the server's custom page whose `COMPONENT` is `name`. The renderer
 * loads it on the page's first visit.
 *
 * @throws when `name` is in Halogen's own `Halogen/` namespace, or is registered already.
 */
export function registerHalogenPage<C>(name: string, load: Loader<C>): void {
    if (name.startsWith('Halogen/') || pages.has(name)) {
        throw new Error(`The Halogen page ${name} is registered already`);
    }
    pages.set(name, load);
}

/**
 * Registers the icon that the server's `Icon::custom(name)` names, which goes wherever a lucide icon goes: a navigation
 * item, an action, a column, or a place of the panel's own that `Panel::icons` gives it. It takes the color of the text
 * around it, as lucide's icons do.
 *
 * @throws when `name` is registered already.
 */
export function registerHalogenIcon(name: string, icon: IconNode): void {
    if (icons.has(name)) throw new Error(`The Halogen icon ${name} is registered already`);
    icons.set(name, icon);
}

/** The loader of the host's component registered as `name`. */
export function registeredComponent(name: string): Loader | undefined {
    return components.get(name);
}

/** The loader of the host's page registered as `name`. */
export function registeredPage(name: string): Loader | undefined {
    return pages.get(name);
}

/** The host's icon registered as `name`. */
export function registeredIcon(name: string): IconNode | undefined {
    return icons.get(name);
}

const loaded = new Map<string, Promise<void>>();

/**
 * Imports the host's asset modules at `urls`, each once, which register their components and pages as they run. A
 * module that fails to load is reported, and its components render as unknown, so that the rest of the panel works.
 */
export function loadAssetModules(urls: string[]): Promise<void> {
    return Promise.all(
        urls.map((url) => {
            let module = loaded.get(url);
            if (!module) {
                module = import(/* @vite-ignore */ url).then(
                    () => undefined,
                    (error: unknown) => console.error('halogen: an asset module failed to load:', url, error),
                );
                loaded.set(url, module);
            }
            return module;
        }),
    ).then(() => undefined);
}
