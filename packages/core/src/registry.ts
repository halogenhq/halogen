import { isBuiltinName } from './components';
import type { Translator } from './i18n';

// `@halogenhq/core/registry`: the host's components, pages and icons, by the names that the server's custom classes
// give them. The page's import map resolves it to the panel's own copy, so that the host's asset modules fill the
// panel's registry. Registrations import nothing of a framework, so that they read the same whatever renders the panel.

// Such as `() => import('./map-picker')`, which loads on its first use.
export type Loader<C = unknown> = () => Promise<{ default: C }>;

// The format of `lucide-static`'s `icon-nodes.json`: the elements of the icon's `<svg>`, on lucide's 24 by 24 grid.
export type IconNode = [tag: string, attributes: Record<string, string | number>][];

// `load` imports the module that defines the tag with `customElements.define`.
export type HalogenElement = { tag: string; load: () => Promise<unknown> };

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
    components.set(name, load);
}

// `name` is the custom page's `COMPONENT`. Throws as `registerHalogenComponent` does.
export function registerHalogenPage<C>(name: string, load: Loader<C>): void {
    assertAvailable(name);
    pages.set(name, load);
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

// `name` is the server plugin's `RichEditorPlugin::NAME`, and the module's default export is its list of TipTap
// extensions, which import `@tiptap/core` as the panel's import map shares it, so that they run on the editor's one
// copy. Throws when `name` is already registered.
export function registerHalogenEditorExtensions(name: string, load: Loader<unknown[]>): void {
    if (editorExtensions.has(name)) throw duplicate(`the editor extensions ${name}`);
    editorExtensions.set(name, load);
}

export function registeredEditorExtensions(name: string): Loader<unknown[]> | undefined {
    return editorExtensions.get(name);
}

export function registeredComponent(name: string): Loader | undefined {
    return components.get(name);
}

export function registeredPage(name: string): Loader | undefined {
    return pages.get(name);
}

// A component or a page.
export function registeredElement(name: string): HalogenElement | undefined {
    return elements.get(name);
}

export function registeredIcon(name: string): IconNode | undefined {
    return icons.get(name);
}

const defined = new Map<string, Promise<string | undefined>>();

// Resolves to the tag once the platform has it, or to `undefined` when the module fails to load or defines no such tag.
// The same promise answers every call, so a renderer may suspend on it.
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

// Imports each module once. One that fails to load is reported, and its components and pages render as missing
// (`describeMissing`), so that the rest of the panel works.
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

// What the notice or the error page in the place of the host's component says. `isBroken` means that its own code
// failed to load.
export function describeMissing(t: Translator, name: string, urls: string[], isBroken = false): string {
    if (isBroken) return t('errors.descriptions.component_failed', { component: name });
    const broken = urls.filter((url) => failed.has(url));
    if (broken.length) return t('errors.descriptions.module_failed', { component: name, module: broken.join(', ') });
    if (urls.length) return t('errors.descriptions.unregistered', { component: name, module: urls.join(', ') });
    return t('errors.descriptions.no_asset_modules', { component: name });
}
