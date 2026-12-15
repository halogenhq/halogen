import {
    isObject,
    cspNonce,
    directionOf,
    followPage,
    followSession,
    hasToasts,
    isMember,
    isSafeUrl,
    keepIconNodes,
    keepPageIconNodes,
    loadCatalog,
    refusalToast,
    subscribeToToasts,
    trackVisits,
    translator,
    visitOptions,
    type SharedProps,
} from '@halogenhq/core';
import { defineHalogenElement, loadAssetModules, registeredElement } from '@halogenhq/core/registry';
import type { Page, SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/react';
import { useSyncExternalStore, type ComponentType } from 'react';
import { Suspense } from '@/components/suspense';
import { needsHeadingProps, renderHooksOn } from '@/components/render-hook';
import { initializeAppearance } from '@/hooks/use-appearance';
import { lazyExport } from '@/lib/lazy';
import { startChunks } from '@/lib/page-chunks';
import { loadHostComponent } from '@/lib/registry';
import { isHalogenPage, pages } from '@/lib/pages';
import { dismissToast, toast } from '@/lib/toast';
import type { PageLayout } from '@/types';

// `name` is such as `Halogen/Resources/Index`.
async function halogenPage(name: string): Promise<ComponentType> {
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    return (await pages[name]()).default as ComponentType;
}

// The layout that the page renders in, which stays mounted across visits between pages that share it. Each page imports
// its own, but the error page: a member's renders in the panel's layout, and anyone else's on its own.
function layoutOf(name: string, page?: Page<SharedPageProps>): 'app' | 'auth' | null {
    if (name === 'Halogen/Error') return page && isMember(page.props) ? 'app' : null;
    return name.startsWith('Halogen/Auth/') || name.startsWith('Halogen/OAuth/') ? 'auth' : 'app';
}

let errorLayout: PageLayout[0] | undefined;

// Words a failed visit's toast.
let current: Partial<SharedProps> = {};

// The server writes `<html lang dir>` on the first page only.
function followLocale({ detail: { page } }: { detail: { page: Page<SharedPageProps> } }) {
    current = page.props;
    document.documentElement.lang = page.props.panel?.locale ?? 'en';
    document.documentElement.dir = directionOf(translator(page.props));
}
initializeAppearance();
trackVisits();
followPage();
followSession({ show: toast, dismiss: dismissToast });
router.on('navigate', followLocale);
router.on('success', followLocale);
// Every toast that the request sent, in its order, such as a save's and its hook's.
router.on('flash', ({ detail: { flash } }) => {
    keepIconNodes(flash);
    flash.toasts?.forEach((notification) => void toast(notification));
    // An action's run that opens its URL in a new tab, which the server checked as it checks every URL it leads to.
    if (flash.openUrl && isSafeUrl(flash.openUrl)) window.open(flash.openUrl, '_blank', 'noopener,noreferrer');
});
// An action over its rate limit answers 429 with the toast that tells when to try again: the page stays and shows it,
// rather than the error page that the response renders.
router.on('httpException', ({ detail: { response } }) => {
    const flash = isObject(response.data) ? (response.data as Partial<Page>).flash : undefined;
    keepIconNodes(flash);
    const refusal = refusalToast(current.panel, translator(current), response.status);
    const notifications = response.status === 429 && flash?.toasts?.length ? flash.toasts : refusal ? [refusal] : [];
    if (notifications.length === 0) return;
    notifications.forEach((notification) => void toast(notification));
    return false;
});

const Toaster = lazyExport(() => import('@/components/toaster'), 'Toaster');

// The `Toaster` mounts with the first toast (`requestToaster`).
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
        if (page) {
            startChunks(page);
            keepPageIconNodes(page.props);
        }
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
        const catalogUrl = page?.props.panel?.catalogUrl;
        const [component] = await Promise.all([
            name.startsWith('Halogen/')
                ? halogenPage(name)
                : Promise.all([modules, import('@/lib/host-page')]).then(([, host]) => host.hostPage(name)),
            name === 'Halogen/Error' && layout
                ? import('@/layouts/app-layout').then((module) => (errorLayout = module.default))
                : null,
            modules,
            // The page's words, in the locale that the visit brings.
            catalogUrl ? loadCatalog(catalogUrl) : null,
        ]);
        return component;
    },
    layout: (name, page) => (layoutOf(name, page as Page<SharedPageProps>) ? errorLayout : null),
    title: (title) => title,
    strictMode: true,
    defaults: { visitOptions },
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
