import './css/app.css';
import { Tooltip } from '@base-ui/react/tooltip';
import { createInertiaApp } from '@inertiajs/react';
import { ThemeProvider } from 'next-themes';
import type { ComponentType, ReactNode } from 'react';
import { Toaster } from '@/components/ui/sonner';
import type { LayoutProps } from '@/types';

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
                    <Toaster richColors />
                </Tooltip.Provider>
            </ThemeProvider>
        );
    },
});
