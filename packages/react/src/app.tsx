import { CSPProvider } from '@base-ui/react/csp-provider';
import { Tooltip } from '@base-ui/react/tooltip';
import type { Page } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/react';
import { createElement, lazy, Suspense, useSyncExternalStore, type ComponentType, type ReactNode } from 'react';
import { initializeAppearance } from '@/hooks/use-appearance';
import { cspNonce } from '@/lib/csp';
import { refusalToast } from '@/lib/errors';
import { translator } from '@/lib/i18n';
import { isMember } from '@/lib/member';
import { loadAssetModules, registeredPage, type CustomPage, type CustomPageProps } from '@/lib/registry';
import { hasToasts, subscribeToToasts, toast } from '@/lib/toast';
import { isSafeUrl } from '@/lib/url';
import type { LayoutProps, SharedData } from '@/types';

const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx');

/** Halogen's own page `name`, such as `Halogen/Resources/Index`. */
async function halogenPage(name: string): Promise<ComponentType> {
    const page = pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`];
    if (!page) throw new Error(`Page not found: ${name}`);
    return (await page()).default;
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
function layoutOf(name: string, page?: Page<SharedData>): keyof typeof layouts | null {
    if (name === 'Halogen/Error') return page && isMember(page.props) ? 'app' : null;
    return name.startsWith('Halogen/Auth/') ? 'auth' : 'app';
}

/** The host's page components, as Inertia renders them, by name: each passes its layout its title unless it sets one. */
const hostPages = new Map<string, CustomPage<never>>();

/**
 * The host's page `name`, which an asset module registers (`lib/registry`). A page that sets no `layout` passes the
 * panel's layout its title and content width, through a wrapper made once, so that a visit back to the page keeps it
 * mounted.
 */
async function hostPage(name: string): Promise<ComponentType> {
    const load = registeredPage(name);
    if (!load) throw new Error(`Page not found: ${name}`);
    const page = (await load()).default;
    if (page.layout) return page as ComponentType;
    let wrapper = hostPages.get(name);
    if (!wrapper) {
        wrapper = Object.assign((props: CustomPageProps<never>) => createElement(page, props), {
            layout: ({ title, maxContentWidth }: CustomPageProps<never>) => ({ title, maxContentWidth }),
        });
        hostPages.set(name, wrapper);
    }
    return wrapper as ComponentType;
}

/** The shared props of the page shown, which a failed visit's toast is worded in. */
let current: Partial<SharedData> = {};

/** Keeps `<html lang dir>`, which the server writes on the first page, on the locale of the page a visit shows. */
function followLocale({ detail: { page } }: { detail: { page: Page<SharedData> } }) {
    current = page.props;
    const { panel, translations } = page.props;
    document.documentElement.lang = panel?.locale ?? 'en';
    document.documentElement.dir = translations?.['layout.direction'] ?? 'ltr';
}
initializeAppearance();
router.on('navigate', followLocale);
router.on('success', followLocale);
router.on('flash', ({ detail: { flash } }) => {
    if (flash.toast) void toast(flash.toast);
    // An action's run that opens its URL in a new tab, which the server checked as it checks every URL it leads to.
    if (flash.openUrl && isSafeUrl(flash.openUrl)) window.open(flash.openUrl, '_blank', 'noopener,noreferrer');
});
// An action over its rate limit answers 429 with the toast that tells when to try again: the page stays and shows it,
// rather than the error page that the response renders.
router.on('httpException', ({ detail: { response } }) => {
    const flash = typeof response.data === 'object' ? (response.data as Partial<Page>).flash : undefined;
    const notification =
        response.status === 429 && flash?.toast
            ? flash.toast
            : refusalToast(current.panel, translator(current), response.status);
    if (!notification) return;
    void toast(notification);
    return false;
});

const Toaster = lazy(() => import('@/components/toaster').then(({ Toaster }) => ({ default: Toaster })));

/** The `Toaster`, mounted with the first toast (`lib/toast`). */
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
        const modules = hasModules ? loadAssetModules(page?.props.panel?.assetModules ?? []) : Promise.resolve();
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
        const layout = layoutOf(name, page as Page<SharedData>);
        return layout ? loadedLayouts[layout] : null;
    },
    title: (title) => title,
    strictMode: true,
    progress: { color: 'var(--primary)' },
    // The progress bar's and the error dialog's `<style>` elements, which the strict `style-src-elem` refuses without it.
    nonce: cspNonce,
    withApp(app) {
        return (
            // Base UI's own `<style>` elements, such as the one that hides a dialog's scroll bar, carry the nonce.
            <CSPProvider nonce={cspNonce}>
                {/* The primitive, not `ui/tooltip`'s provider, which would pull `cn` into the shell chunk. */}
                <Tooltip.Provider delay={0}>
                    {app}
                    <Toasts />
                </Tooltip.Provider>
            </CSPProvider>
        );
    },
});
