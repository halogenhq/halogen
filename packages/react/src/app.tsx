import {
    isObject,
    cspNonce,
    followPage,
    hasToasts,
    isMember,
    isSafeUrl,
    refusalToast,
    retryingLockedSession,
    subscribeToToasts,
    trackRequests,
    translator,
    type SharedProps,
} from '@halogenhq/core';
import { defineHalogenElement, loadAssetModules, registeredElement } from '@halogenhq/core/registry';
import { xhrHttpClient, type Page, type SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/react';
import { useSyncExternalStore, type ComponentType, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { needsHeadingProps, renderHooksOn } from '@/components/render-hook';
import { initializeAppearance } from '@/hooks/use-appearance';
import { lazyExport } from '@/lib/lazy';
import { loadHostComponent } from '@/lib/registry';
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
trackRequests();
followPage();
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
    const flash = isObject(response.data) ? (response.data as Partial<Page>).flash : undefined;
    const refusal = refusalToast(current.panel, translator(current), response.status);
    const notifications = response.status === 429 && flash?.toasts?.length ? flash.toasts : refusal ? [refusal] : [];
    if (notifications.length === 0) return;
    notifications.forEach((notification) => void toast(notification));
    return false;
});

const Toaster = lazyExport(() => import('@/components/toaster'), 'Toaster');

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
        // Heading hooks paint with the heading even when their props arrive on a partial reload.
        const modules = hasModules
            ? loadAssetModules(page?.props.panel?.assetModules ?? []).then(() =>
                  Promise.all(
                      (page ? renderHooksOn(page) : [])
                          .filter((item) => item.propsKey == null || needsHeadingProps(item))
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
            name.startsWith('Halogen/')
                ? halogenPage(name)
                : Promise.all([modules, import('@/lib/host-page')]).then(([, host]) => host.hostPage(name)),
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
