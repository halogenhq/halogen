import type { ComponentType, SVGProps } from 'react';
import {
    isBuiltin,
    type CustomColumn,
    type CustomEntry,
    type CustomField,
    type FieldProps,
    type LayoutProps,
    type ResourceRecord,
    type SharedData,
    type Widget,
    type Width,
} from '@/types';

/**
 * The host's own components and pages, which the host's asset modules (`Panel::asset_module`) register by the names
 * that the server's `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` give them. The renderers look a
 * component up here before they fall back to `UnknownComponent`. An asset module imports the register functions from
 * `@halogenhq/react/registry`, which the page's import map resolves to this module, so that it fills the panel's own
 * registry.
 */

/** A host's schema with its `props` typed by the server's `Props`, which ts-rs exports beside the asset module. */
type WithProps<C, P> = Omit<C, 'props'> & { props: P };

/**
 * What a host's field control receives, as a built-in field does: the field's schema, its value in the form store and
 * the `onChange` that writes it, the id that its label names, the ids that describe it, its error and whether it is
 * disabled. The panel renders the label, the helper text and the error around it.
 */
export type CustomFieldProps<P = unknown> = FieldProps<WithProps<CustomField, P>>;

/** What a host's entry receives: the entry's schema and the record's value. The panel renders its label around it. */
export type CustomEntryProps<P = unknown> = { component: WithProps<CustomEntry, P>; value: unknown };

/** What a host's table cell receives: its column's schema, the record's value and the record. */
export type CustomColumnProps<P = unknown> = {
    column: WithProps<CustomColumn, P>;
    value: unknown;
    record: ResourceRecord;
};

/** What a host's widget receives: its schema, and its `CustomWidget`'s props as `data`. */
export type CustomWidgetProps<P = unknown> = { widget: Widget; data: P };

/** What a host's render hook component receives from its `HookComponent`: its `Props`. */
export type RenderHookProps<P = unknown> = { props: P };

/** What a host's page component receives from its `CustomPage`: the page's title, its content's width and its `Props`. */
export type CustomPageProps<P = unknown> = { title: string; maxContentWidth?: Width | null; props: P };

/**
 * A host's page component. Like Halogen's own pages, it may pass the panel's layout its title, breadcrumbs and header
 * actions through its `layout` property, which defaults to the page's title and content width.
 */
export type CustomPage<P = unknown> = ComponentType<CustomPageProps<P>> & {
    layout?: (props: CustomPageProps<P> & SharedData) => LayoutProps;
};

/** A host's field, entry, table cell, widget or render hook component, often `lazy(() => import(..))` so that it loads on first use. */
// The props are `any` so that a component of any one `Props` registers, which the server's schema types.
// oxlint-disable-next-line typescript/no-explicit-any
export type CustomComponent =
    | ComponentType<CustomFieldProps<any>>
    | ComponentType<CustomEntryProps<any>>
    | ComponentType<CustomColumnProps<any>>
    | ComponentType<CustomWidgetProps<any>>
    | ComponentType<RenderHookProps<any>>;

/** Loads a host's page component, as in `() => import('./reports')`, so that it loads on its first visit. */
export type CustomPageLoader = () => Promise<{ default: CustomPage<never> }>;

/** A host's icon, an SVG component that takes the props of an `<svg>`, as lucide's icons do, such as its `className`. */
export type CustomIcon = ComponentType<SVGProps<SVGSVGElement>>;

const components = new Map<string, CustomComponent>();
const pages = new Map<string, CustomPageLoader>();
const icons = new Map<string, CustomIcon>();

/**
 * Registers the component that renders the server's custom field, column, entry, widget or render hook whose `COMPONENT`
 * is `name`.
 *
 * @throws when `name` is a built-in's, or is registered already.
 */
export function registerHalogenComponent(name: string, component: CustomComponent): void {
    if (isBuiltin({ component: name }) || components.has(name)) {
        throw new Error(`The Halogen component ${name} is registered already`);
    }
    components.set(name, component);
}

/**
 * Registers the page component of the server's custom page whose `COMPONENT` is `name`, by its loader.
 *
 * @throws when `name` is in Halogen's own `Halogen/` namespace, or is registered already.
 */
export function registerHalogenPage<P>(name: string, load: () => Promise<{ default: CustomPage<P> }>): void {
    if (name.startsWith('Halogen/') || pages.has(name)) {
        throw new Error(`The Halogen page ${name} is registered already`);
    }
    pages.set(name, load as CustomPageLoader);
}

/**
 * Registers the icon that the server's `Icon::custom(name)` names, which goes wherever a lucide icon goes: a navigation
 * item, an action, a column, or a place of the panel's own that `Panel::icons` gives it.
 *
 * @throws when `name` is registered already.
 */
export function registerHalogenIcon(name: string, icon: CustomIcon): void {
    if (icons.has(name)) throw new Error(`The Halogen icon ${name} is registered already`);
    icons.set(name, icon);
}

/** The host's component registered as `name`. */
export function registeredComponent(name: string): CustomComponent | undefined {
    return components.get(name);
}

/** The loader of the host's page registered as `name`. */
export function registeredPage(name: string): CustomPageLoader | undefined {
    return pages.get(name);
}

/** The host's icon registered as `name`. */
export function registeredIcon(name: string): CustomIcon | undefined {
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
