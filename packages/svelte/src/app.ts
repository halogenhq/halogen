import {
    isAboveContent,
    isObject,
    cspNonce,
    directionOf,
    followDownloads,
    followElementVisits,
    followGateway,
    followPage,
    followSession,
    followVersion,
    isMember,
    isSafeUrl,
    keepIconNodes,
    keepPageIconNodes,
    loadCatalog,
    refusalToast,
    restoreAddress,
    trackVisits,
    translator,
    type SharedProps,
    renderHooksOn,
    initializeAppearance,
} from '@halogenhq/core';
import { defineHalogenElement, loadAssetModules, modulesOf, registeredElement } from '@halogenhq/core/registry';
import type { Page, SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/svelte';
import { hydrate, mount } from 'svelte';
import PanelApp from '@/components/panel-app.svelte';
import { startChunks } from '@/lib/page-chunks';
import { appOptions, loadPage } from '@/lib/panel-app';
import { providePanel } from '@/lib/panel-context.svelte';
import { loadHostComponent } from '@/lib/registry';
import { dismissToast, toast } from '@/lib/toast';
import { markHydrated } from '@/lib/use-hydrated.svelte';
import type { PageLayout } from '@/types';

// The layout that the page renders in, which stays mounted across visits between pages that share it. Each page imports
// its own, but the error page: a member's renders in the panel's layout, and anyone else's on its own.
function layoutOf(name: string, page?: Page<SharedPageProps>): 'app' | 'auth' | null {
    if (name === 'Halogen/Error') return page && isMember(page.props) ? 'app' : null;
    return name.startsWith('Halogen/Auth/') || name.startsWith('Halogen/OAuth/') ? 'auth' : 'app';
}

let errorLayout: PageLayout[0] | undefined;
let host: typeof import('@/lib/host-page') | undefined;

// Words a failed visit's toast.
let current: Partial<SharedProps> = {};

// The server writes `<html lang dir>` on the first page only.
function followLocale({ detail: { page } }: { detail: { page: Page<SharedPageProps> } }) {
    current = page.props;
    const root = document.documentElement;
    const lang = page.props.panel?.locale ?? 'en';
    const dir = directionOf(translator(page.props));
    // Each answer comes here, and a write styles the whole document again even when the value stays.
    if (root.lang !== lang) root.lang = lang;
    if (root.dir !== dir) root.dir = dir;
}
initializeAppearance();
trackVisits();
followPage();
followSession({ show: toast, dismiss: dismissToast });
followVersion(toast);
followGateway();
followDownloads();
followElementVisits();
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

let place: string | undefined;

// Svelte stops a page's components before it removes them, so a control that goes with the focus in it would run its
// `blur` handler on values that no longer follow anything (`derived_inert`). The focus leaves while the page still runs.
function leaveFocus({ component, url }: Page) {
    const next = `${component} ${new URL(url, window.location.href).pathname}`;
    if (place !== undefined && place !== next) (document.activeElement as HTMLElement | null)?.blur();
    place = next;
}

void createInertiaApp({
    ...appOptions,
    resolve: async (name, page) => {
        if (page) {
            restoreAddress(page.url);
            startChunks(page);
            keepPageIconNodes(page.props);
        }
        const layout = layoutOf(name, page);
        // The host's components and pages render in the panel's layout, whose pages wait for the asset modules that
        // they show, and in the login pages' only through the render hooks that guests get.
        const hasModules = layout === 'app' || (layout === 'auth' && !!page?.props.panel?.renderHooks?.length);
        // The components that the page paints with, and not those whose props it asks for later.
        const modules = hasModules
            ? loadAssetModules(page ? modulesOf(page) : []).then(() =>
                  Promise.all(
                      (page ? renderHooksOn(page) : [])
                          .filter((item) => item.propsKey == null || isAboveContent(item.hook))
                          .map((item) =>
                              registeredElement(item.component)
                                  ? defineHalogenElement(item.component)
                                  : loadHostComponent(item.component),
                          ),
                  ),
              )
            : Promise.resolve();
        const catalogUrl = page?.props.panel?.catalogUrl;
        const [module] = await Promise.all([
            name.startsWith('Halogen/')
                ? loadPage(name)
                : Promise.all([modules, host ?? import('@/lib/host-page')]).then(([, code]) =>
                      (host = code).hostPage(name),
                  ),
            name === 'Halogen/Error' && layout
                ? import('@/layouts/app-layout.svelte').then((module) => (errorLayout = module.default))
                : null,
            modules,
            // The page's words, in the locale that the visit brings.
            catalogUrl ? loadCatalog(catalogUrl) : null,
        ]);
        if (page) leaveFocus(page);
        return module;
    },
    setup: ({ el, App, props }) => {
        if (!el) return;
        const start = el.hasAttribute('data-server-rendered') ? hydrate : mount;
        start(PanelApp, { target: el, props: { App, props }, context: providePanel() });
        markHydrated();
    },
    layout: (name, page) => (layoutOf(name, page as Page<SharedPageProps>) ? errorLayout : null),
    progress: { color: 'var(--primary)' },
    // The progress bar's and the error dialog's `<style>` elements, which the strict `style-src-elem` refuses without it.
    nonce: cspNonce,
});
