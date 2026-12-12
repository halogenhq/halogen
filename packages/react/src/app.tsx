import {
    breadcrumbItems,
    cspNonce,
    hasToasts,
    isMember,
    isSafeUrl,
    refusalToast,
    retryingLockedSession,
    subscribeToToasts,
    translator,
    type CustomPageProps,
    type SharedProps,
    type SubNavigationItem,
} from '@halogenhq/core';
import {
    defineHalogenElement,
    describeMissing,
    loadAssetModules,
    registeredElement,
    registeredPage,
} from '@halogenhq/core/registry';
import { xhrHttpClient, type Page, type SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router, setLayoutProps, usePage } from '@inertiajs/react';
import { createElement, lazy, useSyncExternalStore, type ComponentType, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { HostElement } from '@/components/host-element';
import { renderHooksOn } from '@/components/render-hook';
import { initializeAppearance } from '@/hooks/use-appearance';
import { loadHostComponent, type CustomPage } from '@/lib/registry';
import { isHalogenPage, pages } from '@/lib/pages';
import { toast } from '@/lib/toast';
import type { LayoutProps } from '@/types';

/** Halogen's own page `name`, such as `Halogen/Resources/Index`. */
async function halogenPage(name: string): Promise<ComponentType> {
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    return (await pages[name]()).default as ComponentType;
}

const layouts = {
    app: () => import('@/layouts/app-layout'),
    auth: () => import('@/layouts/auth-layout'),
};
const loadedLayouts: Partial<Record<keyof typeof layouts, ComponentType<LayoutProps & { children: ReactNode }>>> = {};

/**
 * The persistent layout of a page: it stays mounted across visits between pages that share it. A member's error page
 * renders in the panel's layout, and anyone else's on its own.
 */
function layoutOf(name: string, page?: Page<SharedPageProps>): keyof typeof layouts | null {
    if (name === 'Halogen/Error') return page && isMember(page.props) ? 'app' : null;
    return name.startsWith('Halogen/Auth/') || name.startsWith('Halogen/OAuth/') ? 'auth' : 'app';
}

/** The host's page components, as Inertia renders them, by name, each with the layout's header. */
const hostPages = new Map<string, CustomPage<never>>();

// Loaded with the first host page that has header actions, since the shell draws no action of its own.
const PageHeaderActions = lazy(() =>
    import('@/components/actions/page-header-actions').then((module) => ({ default: module.PageHeaderActions })),
);

// Loaded with the first host page in a cluster.
const SubNavigation = lazy(() =>
    import('@/components/sub-navigation').then((module) => ({ default: module.SubNavigation })),
);

/** A host page's content, beside the sub-navigation of the cluster that it joins. */
function HostContent({ items, children }: { items?: SubNavigationItem[]; children: ReactNode }) {
    if (!items?.length) return children;
    return (
        <Suspense>
            <SubNavigation items={items}>{children}</SubNavigation>
        </Suspense>
    );
}

/**
 * The header of a host's page in the panel's layout: what the page's own `layout` gives, or else its title and content
 * width, with the breadcrumbs of the cluster that it joins unless its `layout` gives its own, followed by the header
 * actions that the server gives it. Both functions are arrow functions, since Inertia takes a `layout` that has a
 * prototype for a layout component rather than for one that returns the layout's props.
 */
const hostLayout =
    (layout?: CustomPage<never>['layout']) =>
    (props: CustomPageProps<never> & SharedProps): LayoutProps => {
        const own = layout?.(props) ?? { title: props.title, maxContentWidth: props.maxContentWidth };
        const server = props.headerActions?.length ? (
            <Suspense>
                <PageHeaderActions actions={props.headerActions} states={props.actionStates ?? {}} />
            </Suspense>
        ) : undefined;
        return {
            ...own,
            breadcrumbs: own.breadcrumbs ?? breadcrumbItems(props.breadcrumbs),
            actions:
                own.actions && server ? (
                    <>
                        {own.actions}
                        {server}
                    </>
                ) : (
                    (own.actions ?? server)
                ),
        };
    };

/**
 * The host's page `name`, which an asset module registers as a component (`registerHalogenPage`) or a custom element
 * (`registerHalogenElement`), in a wrapper made once, so that a visit back to the page keeps it mounted. The wrapper
 * draws the page beside the sub-navigation of the cluster that it joins, and passes the panel's layout the page's
 * header with the actions that the server gives it; an element's page passes it what its `halogen-layout` says too. A page that no asset module registers, or whose code fails to load, is the
 * panel's error page (`missingPage`).
 */
async function hostPage(name: string): Promise<ComponentType> {
    const made = hostPages.get(name);
    if (made) return made as ComponentType;
    let wrapper: CustomPage<never>;
    if (registeredElement(name)) {
        wrapper = Object.assign(
            ({ title, maxContentWidth, props, subNavigation }: CustomPageProps<never>) => (
                <HostContent items={subNavigation}>
                    <Suspense>
                        <HostElement name={name} props={{ title, maxContentWidth, props }} onLayout={setLayoutProps} />
                    </Suspense>
                </HostContent>
            ),
            { layout: hostLayout() },
        );
    } else {
        const load = registeredPage(name);
        if (!load) return missingPage(name, false);
        let page: CustomPage<never>;
        try {
            page = (await load()).default as CustomPage<never>;
        } catch (error) {
            console.error(`halogen: the code of the page ${name} failed to load:`, error);
            return missingPage(name, true);
        }
        wrapper = Object.assign(
            (props: CustomPageProps<never>) => (
                <HostContent items={props.subNavigation}>{createElement(page, props)}</HostContent>
            ),
            { layout: hostLayout(page.layout) },
        );
    }
    hostPages.set(name, wrapper);
    return wrapper as ComponentType;
}

/**
 * The panel's error page in place of the host's page `name`, in the panel's layout, which names the page and says why
 * it doesn't render (`describeMissing`): no asset module registers it, its module failed to load, or its own code did
 * when `isBroken`.
 */
async function missingPage(name: string, isBroken: boolean): Promise<ComponentType> {
    const { default: ErrorPage } = await pages['Halogen/Error']();
    const error = { status: 404, message: '' };
    return Object.assign(
        () => {
            const { props } = usePage();
            const description = describeMissing(translator(props), name, props.panel.assetModules ?? [], isBroken);
            return <ErrorPage error={error} description={description} />;
        },
        { layout: (props: SharedProps) => ErrorPage.layout({ ...props, error }) },
    );
}

/** The shared props of the page shown, which a failed visit's toast is worded in. */
let current: Partial<SharedProps> = {};

/** Keeps `<html lang dir>`, which the server writes on the first page, on the locale of the page a visit shows. */
function followLocale({ detail: { page } }: { detail: { page: Page<SharedPageProps> } }) {
    current = page.props;
    const { panel, translations } = page.props;
    document.documentElement.lang = panel?.locale ?? 'en';
    document.documentElement.dir = translations?.['layout.direction'] ?? 'ltr';
}
initializeAppearance();
router.on('navigate', followLocale);
router.on('success', followLocale);
// Every toast that the request sent, in its order, such as a save's and its hook's.
router.on('flash', ({ detail: { flash } }) => {
    flash.toasts?.forEach((notification) => void toast(notification));
    // An action's run that opens its URL in a new tab, which the server checked as it checks every URL it leads to.
    if (flash.openUrl && isSafeUrl(flash.openUrl)) window.open(flash.openUrl, '_blank', 'noopener,noreferrer');
});
// An action over its rate limit answers 429 with the toast that tells when to try again: the page stays and shows it,
// rather than the error page that the response renders.
router.on('httpException', ({ detail: { response } }) => {
    const flash = typeof response.data === 'object' ? (response.data as Partial<Page>).flash : undefined;
    const refusal = refusalToast(current.panel, translator(current), response.status);
    const notifications = response.status === 429 && flash?.toasts?.length ? flash.toasts : refusal ? [refusal] : [];
    if (notifications.length === 0) return;
    notifications.forEach((notification) => void toast(notification));
    return false;
});

const Toaster = lazy(() => import('@/components/toaster').then(({ Toaster }) => ({ default: Toaster })));

/** The `Toaster`, mounted with the first toast (`requestToaster`). */
function Toasts() {
    const shown = useSyncExternalStore(subscribeToToasts, hasToasts);
    return shown ? (
        <Suspense>
            <Toaster />
        </Suspense>
    ) : null;
}

void createInertiaApp({
    resolve: async (name, page) => {
        const layout = layoutOf(name, page);
        // The host's components and pages render in the panel's layout, whose pages wait for its asset modules, and in
        // the login pages' only through the render hooks that guests get.
        const hasModules = layout === 'app' || (layout === 'auth' && !!page?.props.panel?.renderHooks?.length);
        // The page waits for its render hooks' custom elements and components too, so that they paint with it rather
        // than push it down as they load; one whose props the page asks for later waits for them anyway.
        const modules = hasModules
            ? loadAssetModules(page?.props.panel?.assetModules ?? []).then(() =>
                  Promise.all(
                      (page ? renderHooksOn(page) : [])
                          .filter((item) => item.propsKey == null)
                          .map((item) =>
                              registeredElement(item.component)
                                  ? defineHalogenElement(item.component)
                                  : loadHostComponent(item.component),
                          ),
                  ),
              )
            : Promise.resolve();
        // Loaded with the page, so that `layout` can return the component synchronously.
        const [component] = await Promise.all([
            name.startsWith('Halogen/') ? halogenPage(name) : modules.then(() => hostPage(name)),
            layout && !loadedLayouts[layout]
                ? layouts[layout]().then((module) => (loadedLayouts[layout] = module.default))
                : null,
            modules,
        ]);
        return component;
    },
    layout: (name, page) => {
        const layout = layoutOf(name, page as Page<SharedPageProps>);
        return layout ? loadedLayouts[layout] : null;
    },
    title: (title) => title,
    http: retryingLockedSession(xhrHttpClient),
    strictMode: true,
    progress: { color: 'var(--primary)' },
    // The progress bar's and the error dialog's `<style>` elements, which the strict `style-src-elem` refuses without it.
    nonce: cspNonce,
    withApp(app) {
        return (
            <>
                {app}
                <Toasts />
            </>
        );
    },
});
