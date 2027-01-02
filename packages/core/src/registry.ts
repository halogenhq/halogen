import { isBuiltinName } from './components';
import type { AssetModule, RenderHookComponent } from './contract.gen';
import type { Translator } from './i18n';
import { loadShown } from './part-load-error';
import { placeOf, renderHooksAt } from './render-hooks';
import { reportFailure } from './report-failure';

// `@halogenhq/core/registry`: the host's components, pages and icons, by the names that the server's custom classes
// give them. The page's import map resolves it to the panel's own copy, so that the host's asset modules fill the
// panel's registry. Registrations import nothing of a framework, so that they read the same whatever renders the panel.

// Such as `() => import('./map-picker')`, which loads on its first use.
export type Loader<C = unknown> = () => Promise<{ default: C }>;

// The format of `lucide-static`'s `icon-nodes.json`: the elements of the icon's `<svg>`, on lucide's 24 by 24 grid.
export type IconNode = [tag: string, attributes: Record<string, string | number>][];

// `load` imports the module that defines the tag with `customElements.define`.
type HalogenElement = { tag: string; load: () => Promise<unknown> };

const components = new Map<string, Loader>();
const pages = new Map<string, Loader>();
const elements = new Map<string, HalogenElement>();
const icons = new Map<string, IconNode>();
const editorExtensions = new Map<string, Loader<unknown[]>>();

function duplicate(name: string) {
    return new Error(`Another module already registered ${name}. Remove the duplicate registration or rename it.`);
}

function assertAvailable(name: string) {
    if (isBuiltinName(name)) {
        throw new Error(`${name} is a built-in Halogen component. Choose a different name.`);
    }
    if (name.startsWith('Halogen/')) {
        throw new Error(`${name} uses the reserved Halogen/ prefix. Use your own namespace.`);
    }
    if (components.has(name) || pages.has(name) || elements.has(name)) throw duplicate(name);
}

// `name` is the `COMPONENT` of the server's custom field, column, entry, filter, layout, widget or render hook. Throws
// when it belongs to a built-in, starts with `Halogen/` or is already registered.
export function registerHalogenComponent<C>(name: string, load: Loader<C>): void {
    assertAvailable(name);
    components.set(name, () => loadShown(load));
}

// `name` is the custom page's `COMPONENT`. Throws as `registerHalogenComponent` does.
export function registerHalogenPage<C>(name: string, load: Loader<C>): void {
    assertAvailable(name);
    pages.set(name, () => loadShown(load));
}

// Every renderer hosts a custom element, and gives it the component's props as properties (`HalogenFieldElement` and
// the others). Throws as `registerHalogenComponent` does, and when `tag` isn't a custom element's name or is under
// Halogen's own `halogen-` prefix.
export function registerHalogenElement(name: string, tag: string, load: () => Promise<unknown>): void {
    if (!/^[a-z][a-z0-9._]*-[a-z0-9._-]*$/.test(tag)) {
        throw new Error(`The custom element ${tag} of ${name} needs a lowercase name with a hyphen, such as forge-map`);
    }
    if (tag.startsWith('halogen-')) {
        throw new Error(`The custom element ${tag} of ${name} is under Halogen's own halogen- prefix`);
    }
    assertAvailable(name);
    elements.set(name, { tag, load });
}

// The icon goes wherever a lucide icon does, and takes the color of the text around it. Throws when `name` is already
// registered.
export function registerHalogenIcon(name: string, icon: IconNode): void {
    if (icons.has(name)) throw duplicate(`the icon ${name}`);
    icons.set(name, icon);
}

// `name` is the server's `RichEditorExtension::NAME`, and the module's default export is its list of TipTap
// extensions, which import `@tiptap/core` as the panel's import map shares it, so that they run on the editor's one
// copy. Throws when `name` is already registered.
export function registerHalogenEditorExtensions(name: string, load: Loader<unknown[]>): void {
    if (editorExtensions.has(name)) throw duplicate(`the editor extensions ${name}`);
    editorExtensions.set(name, () => loadShown(load));
}

/** @internal */
export function registeredEditorExtensions(name: string): Loader<unknown[]> | undefined {
    return editorExtensions.get(name);
}

/** @internal */
export function registeredComponent(name: string): Loader | undefined {
    return components.get(name);
}

/** @internal */
export function registeredPage(name: string): Loader | undefined {
    return pages.get(name);
}

// A component or a page.
/** @internal */
export function registeredElement(name: string): HalogenElement | undefined {
    return elements.get(name);
}

/** @internal */
export function registeredIcon(name: string): IconNode | undefined {
    return icons.get(name);
}

const defined = new Map<string, Promise<string | undefined>>();

// Resolves to the tag once the platform has it, or to `undefined` when the module fails to load or defines no such tag.
// The same promise answers every call, so a renderer may suspend on it.
/** @internal */
export function defineHalogenElement(name: string): Promise<string | undefined> {
    let tag = defined.get(name);
    if (!tag) {
        const element = elements.get(name);
        tag = element
            ? loadShown(element.load).then(
                  () => {
                      if (customElements.get(element.tag)) return element.tag;
                      reportFailure(
                          new Error(`halogen: the module of ${name} defines no custom element ${element.tag}`),
                      );
                      return undefined;
                  },
                  (cause: unknown) => {
                      const failure = `halogen: the module of the custom element ${element.tag} failed to load`;
                      reportFailure(new Error(failure, { cause }));
                      return undefined;
                  },
              )
            : Promise.resolve(undefined);
        defined.set(name, tag);
    }
    return tag;
}

const loaded = new Map<string, Promise<void>>();
const settled = new Set<string>();
const failed = new Set<string>();

const lists = (module: AssetModule) => !!(module.components?.length || module.pages?.length);

// Every `component` that `value` names: a field's, a column's, a widget's and the others'. A built-in's name is no
// module's.
function namedComponents(value: unknown, found: Set<string>) {
    if (Array.isArray(value)) {
        for (const item of value) namedComponents(item, found);
    } else if (value !== null && typeof value === 'object') {
        const { component } = value as { component?: unknown };
        if (typeof component === 'string') found.add(component);
        for (const item of Object.values(value)) namedComponents(item, found);
    }
}

// The asset modules that `page` waits for: each that lists nothing, and each that lists the page's component or a
// component that it shows, in its props or in one of the render hooks on it. The shared `panel` names every render
// hook, so only the hooks that the page shows count. A component that a later response brings waits for its own
// module (`moduleLoading`).
/** @internal */
export function modulesOf(page: { component: string; props: object }): AssetModule[] {
    const { panel, ...props } = page.props as {
        panel?: { assetModules?: AssetModule[]; renderHooks?: RenderHookComponent[] };
    };
    const modules = panel?.assetModules ?? [];
    if (!modules.some(lists)) return modules;
    const shown = new Set(renderHooksAt(panel?.renderHooks, placeOf(page)).map((item) => item.component));
    namedComponents(props, shown);
    return modules.filter(
        (module) =>
            !lists(module) ||
            module.pages?.includes(page.component) ||
            module.components?.some((name) => shown.has(name)),
    );
}

// A module's stylesheets go where the server writes them, before the panel's own, so that the host's rules win.
function linkStylesheet(href: string): Promise<void> {
    const links = document.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]');
    if ([...links].some((link) => link.getAttribute('href') === href)) return Promise.resolve();
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = href;
    const loading = new Promise<void>((resolve) => {
        link.addEventListener('load', () => resolve());
        link.addEventListener('error', () => {
            reportFailure(new Error(`halogen: an asset module's stylesheet failed to load: ${href}`));
            resolve();
        });
    });
    const place = document.querySelector('meta[name="halogen-module-stylesheets"]');
    if (place) place.before(link);
    else document.head.append(link);
    return loading;
}

function loadModule({ url, stylesheets = [] }: AssetModule): Promise<void> {
    let module = loaded.get(url);
    if (!module) {
        module = Promise.all([
            loadShown(() => import(/* @vite-ignore */ url)).then(
                () => undefined,
                (cause: unknown) => {
                    failed.add(url);
                    reportFailure(new Error(`halogen: an asset module failed to load: ${url}`, { cause }));
                },
            ),
            ...stylesheets.map(linkStylesheet),
        ]).then(() => void settled.add(url));
        loaded.set(url, module);
    }
    return module;
}

// Imports each module once, with its stylesheets. One that fails to load is reported, and its components and pages
// render as missing (`describeMissing`), so that the rest of the panel works.
/** @internal */
export function loadAssetModules(modules: AssetModule[]): Promise<void> {
    return Promise.all(modules.map(loadModule)).then(() => undefined);
}

// The load of the module that lists `name` and hasn't loaded yet, as when a partial reload brings a component that the
// page didn't show. The same promise answers every call, so a renderer may suspend on it.
/** @internal */
export function moduleLoading(name: string, modules: AssetModule[]): Promise<void> | undefined {
    const module = modules.find(
        (module) => !settled.has(module.url) && (module.components?.includes(name) || module.pages?.includes(name)),
    );
    return module && loadModule(module);
}

// Whether loading again may bring the host's component `name`, which shows as missing.
/** @internal */
export function hasFailedModule(name: string, modules: AssetModule[]): boolean {
    return defined.has(name) || modules.some((module) => failed.has(module.url));
}

// Loads what failed of the component `name` again: the asset modules, and the code of its custom element, which
// `defineHalogenElement` then asks for anew. Resolves once the modules have loaded or failed again.
/** @internal */
export function retryHostPart(name: string, modules: AssetModule[]): Promise<void> {
    const element = elements.get(name);
    if (!element || !customElements.get(element.tag)) defined.delete(name);
    const broken = modules.filter((module) => failed.has(module.url));
    for (const { url } of broken) {
        failed.delete(url);
        settled.delete(url);
        loaded.delete(url);
    }
    return loadAssetModules(broken);
}

const reported = new Set<string>();

// What the notice or the error page in the place of the host's component says. `isBroken` means that its own code
// failed to load. The console names the component and its modules, for the developer alone.
/** @internal */
export function describeMissing(t: Translator, name: string, modules: AssetModule[], isBroken = false): string {
    if (isBroken) return t('errors.descriptions.component_failed');
    if (!modules.some((module) => failed.has(module.url)) && !reported.has(name)) {
        reported.add(name);
        const urls = modules.map((module) => module.url).join(', ');
        const names = [...components.keys(), ...pages.keys(), ...elements.keys()].sort().join(', ');
        const registered = names && ` They register ${names}: register it under the name that the server uses.`;
        reportFailure(
            new Error(`halogen: no asset module registers ${name}. The panel loads ${urls || 'none'}.${registered}`),
        );
    }
    return t('errors.descriptions.module_failed');
}
