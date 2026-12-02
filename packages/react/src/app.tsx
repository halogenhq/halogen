import './css/app.css';
import { Tooltip } from '@base-ui/react/tooltip';
import type { Page } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/react';
import { ThemeProvider } from 'next-themes';
import { lazy, Suspense, useSyncExternalStore, type ComponentType, type ReactNode } from 'react';
import { hasToasts, subscribeToToasts, toast } from '@/lib/toast';
import type { LayoutProps, SharedData } from '@/types';

const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx');

const layouts = {
    app: () => import('@/layouts/app-layout'),
    auth: () => import('@/layouts/auth-layout'),
};
const loadedLayouts: Partial<Record<keyof typeof layouts, ComponentType<LayoutProps & { children: ReactNode }>>> = {};

/** The persistent layout of a page: it stays mounted across visits between pages that share it. */
function layoutOf(name: string): keyof typeof layouts | null {
    if (name === 'Halogen/Error') return null;
    return name.startsWith('Halogen/Auth/') ? 'auth' : 'app';
}

/** Keeps `<html lang dir>`, which the server writes on the first page, on the locale of the page a visit shows. */
function followLocale({ detail: { page } }: { detail: { page: Page<SharedData> } }) {
    const { panel, translations } = page.props;
    document.documentElement.lang = panel?.locale ?? 'en';
    document.documentElement.dir = translations?.['layout.direction'] ?? 'ltr';
}
router.on('navigate', followLocale);
router.on('success', followLocale);
router.on('flash', ({ detail: { flash } }) => void (flash.toast && toast(flash.toast)));
// An action over its rate limit answers 429 with the toast that tells when to try again: the page stays and shows it,
// rather than the error page that the response renders.
router.on('httpException', ({ detail: { response } }) => {
    const flash = typeof response.data === 'object' ? (response.data as Partial<Page>).flash : undefined;
    if (response.status !== 429 || !flash?.toast) return;
    void toast(flash.toast);
    return false;
});

const Toaster = lazy(() => import('@/components/ui/sonner').then(({ Toaster }) => ({ default: Toaster })));

/** The `Toaster`, mounted with the first toast (`lib/toast`). */
function Toasts() {
    const shown = useSyncExternalStore(subscribeToToasts, hasToasts);
    return shown ? (
        <Suspense>
            <Toaster richColors />
        </Suspense>
    ) : null;
}

void createInertiaApp({
    resolve: async (name) => {
        const page = pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`];
        if (!page) throw new Error(`Page not found: ${name}`);
        const layout = layoutOf(name);
        // Loaded with the page, so that `layout` can return the component synchronously.
        const [module] = await Promise.all([
            page(),
            layout && !loadedLayouts[layout]
                ? layouts[layout]().then((module) => (loadedLayouts[layout] = module.default))
                : null,
        ]);
        return module.default;
    },
    layout: (name) => {
        const layout = layoutOf(name);
        return layout ? loadedLayouts[layout] : null;
    },
    title: (title) => title,
    strictMode: true,
    progress: { color: 'var(--primary)' },
    withApp(app) {
        return (
            <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
                {/* The primitive, not `ui/tooltip`'s provider, which would pull `cn` into the shell chunk. */}
                <Tooltip.Provider delay={0}>
                    {app}
                    <Toasts />
                </Tooltip.Provider>
            </ThemeProvider>
        );
    },
});
