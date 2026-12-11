import { isBuiltin } from './components';
import { isBuiltinFilter } from './filters';
import type { Translator } from './i18n';

/**
 * The host's own components, pages and icons, which the host's asset modules (`Panel::asset_module`) register by the
 * names that the server's `CustomField`, `CustomColumn`, `CustomEntry`, `CustomFilter`, `CustomLayout`, `CustomWidget`,
 * `HookComponent`, `CustomPage` and `Icon::custom` give them. The renderer looks a component up here before it falls back to `UnknownComponent`. An
 * asset module imports the register functions from `@halogenhq/core/registry`, which the page's import map resolves to
 * the panel's own copy of this module, so that it fills the panel's registry. Its registrations import nothing of a
 * framework, so that they read the same whatever renders the panel.
 *
 * A component is either the renderer's own, registered by its loader with `registerHalogenComponent` or
 * `registerHalogenPage`, or a custom element, registered with `registerHalogenElement`, which every renderer hosts.
 */

/** Loads a host's component or page, as in `() => import('./map-picker')`, so that it loads on its first use. */
export type Loader<C = unknown> = () => Promise<{ default: C }>;

/**
 * An icon as lucide describes one, the format of `lucide-static`'s `icon-nodes.json`: the elements that the icon's
 * `<svg>` holds, each its tag and its attributes, drawn on lucide's 24 by 24 grid, which every lucide package draws.
 */
export type IconNode = [tag: string, attributes: Record<string, string | number>][];

/** A host's custom element: its tag, and the loader of the module that defines it with `customElements.define`. */
export type HalogenElement = { tag: string; load: () => Promise<unknown> };

const components = new Map<string, Loader>();
const pages = new Map<string, Loader>();
const elements = new Map<string, HalogenElement>();
const icons = new Map<string, IconNode>();
const editorExtensions = new Map<string, Loader<unknown[]>>();

/** Whether `name` is a component or page that is registered already. */
function isRegistered(name: string): boolean {
    return components.has(name) || pages.has(name) || elements.has(name);
}

/**
 * Registers the loader of the component that renders the server's custom field, column, entry, filter, layout, widget or
 * render hook whose `COMPONENT` is `name`. The renderer loads it the first time a page shows it.
 *
 * @throws when `name` is a built-in's, or is registered already.
 */
export function registerHalogenComponent<C>(name: string, load: Loader<C>): void {
    if (isBuiltin({ component: name }) || isBuiltinFilter(name) || isRegistered(name)) {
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
    if (name.startsWith('Halogen/') || isRegistered(name)) {
        throw new Error(`The Halogen page ${name} is registered already`);
    }
    pages.set(name, load);
}

/**
 * Registers the custom element `tag` as the component or page whose `COMPONENT` is `name`, with the loader of the
 * module that defines it as it runs, as in `registerHalogenElement('RedirectsNotice', 'redirects-notice', () =>
 * import('./redirects-notice.js'))`. Every renderer hosts it: it loads the module the first time a page shows the
 * component, and renders the tag with the component's props as properties (`HalogenFieldElement` and the others).
 *
 * @throws when `tag` isn't a custom element's name, with a hyphen, or is under Halogen's own `halogen-` prefix, and
 * when `name` is a built-in's, in Halogen's `Halogen/` namespace, or is registered already.
 */
export function registerHalogenElement(name: string, tag: string, load: () => Promise<unknown>): void {
    if (!/^[a-z][a-z0-9._]*-[a-z0-9._-]*$/.test(tag)) {
        throw new Error(`The custom element ${tag} of ${name} needs a lowercase name with a hyphen, such as forge-map`);
    }
    if (tag.startsWith('halogen-')) {
        throw new Error(`The custom element ${tag} of ${name} is under Halogen's own halogen- prefix`);
    }
    if (isBuiltin({ component: name }) || isBuiltinFilter(name) || name.startsWith('Halogen/') || isRegistered(name)) {
        throw new Error(`The Halogen component ${name} is registered already`);
    }
    elements.set(name, { tag, load });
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

/**
 * Registers the TipTap extensions of the rich editor plugin that the server's `RichEditorPlugin::NAME` names, which a
 * rich editor with `plugin::<P>()` loads beside its own. The module's default export is the list of extensions, which
 * import `@tiptap/core` as the panel's import map shares it, so that they run on the editor's one copy.
 *
 * @throws when `name` is registered already.
 */
export function registerHalogenEditorExtensions(name: string, load: Loader<unknown[]>): void {
    if (editorExtensions.has(name)) throw new Error(`The Halogen editor extensions ${name} are registered already`);
    editorExtensions.set(name, load);
}

/** The loader of the rich editor plugin's extensions registered as `name`. */
export function registeredEditorExtensions(name: string): Loader<unknown[]> | undefined {
    return editorExtensions.get(name);
}

/** The loader of the host's component registered as `name`. */
export function registeredComponent(name: string): Loader | undefined {
    return components.get(name);
}

/** The loader of the host's page registered as `name`. */
export function registeredPage(name: string): Loader | undefined {
    return pages.get(name);
}

/** The host's custom element registered as `name`, a component or a page. */
export function registeredElement(name: string): HalogenElement | undefined {
    return elements.get(name);
}

/** The host's icon registered as `name`. */
export function registeredIcon(name: string): IconNode | undefined {
    return icons.get(name);
}

const defined = new Map<string, Promise<string | undefined>>();

/**
 * Loads the module of the custom element registered as `name`, once, and resolves to its tag once the platform has
 * it, or to `undefined` when the module fails to load or defines no such tag, which the renderer shows as an unknown
 * component. The same promise answers every call, so a renderer may suspend on it.
 */
export function defineHalogenElement(name: string): Promise<string | undefined> {
    let tag = defined.get(name);
    if (!tag) {
        const element = elements.get(name);
        tag = element
            ? element.load().then(
                  () => {
                      if (customElements.get(element.tag)) return element.tag;
                      console.error(`halogen: the module of ${name} defines no custom element ${element.tag}`);
                      return undefined;
                  },
                  (error: unknown) => {
                      console.error(`halogen: the module of the custom element ${element.tag} failed to load:`, error);
                      return undefined;
                  },
              )
            : Promise.resolve(undefined);
        defined.set(name, tag);
    }
    return tag;
}

const loaded = new Map<string, Promise<void>>();
const failed = new Set<string>();

/**
 * Imports the host's asset modules at `urls`, each once, which register their components and pages as they run. A
 * module that fails to load is reported, and its components and pages render as missing (`describeMissing`), so that
 * the rest of the panel works.
 */
export function loadAssetModules(urls: string[]): Promise<void> {
    return Promise.all(
        urls.map((url) => {
            let module = loaded.get(url);
            if (!module) {
                module = import(/* @vite-ignore */ url).then(
                    () => undefined,
                    (error: unknown) => {
                        failed.add(url);
                        console.error('halogen: an asset module failed to load:', url, error);
                    },
                );
                loaded.set(url, module);
            }
            return module;
        }),
    ).then(() => undefined);
}

/**
 * Why the host's component or page `name` doesn't render, which the notice or the error page in its place says: its
 * own code failed to load when `isBroken`, or else the panel's asset modules at `urls` failed to load, or loaded and
 * register no such name, or there are none.
 */
export function describeMissing(t: Translator, name: string, urls: string[], isBroken = false): string {
    if (isBroken) return t('errors.descriptions.component_failed', { component: name });
    const broken = urls.filter((url) => failed.has(url));
    if (broken.length) return t('errors.descriptions.module_failed', { component: name, module: broken.join(', ') });
    if (urls.length) return t('errors.descriptions.unregistered', { component: name, module: urls.join(', ') });
    return t('errors.descriptions.no_asset_modules', { component: name });
}
