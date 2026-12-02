import './css/app.css';
import { Tooltip } from '@base-ui/react/tooltip';
import { createInertiaApp } from '@inertiajs/react';
import { ThemeProvider } from 'next-themes';
import type { ComponentType } from 'react';
import { Toaster } from '@/components/ui/sonner';

const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx');

void createInertiaApp({
    resolve: async (name) => {
        const page = pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`];
        if (!page) throw new Error(`Page not found: ${name}`);
        return (await page()).default;
    },
    title: (title) => title,
    progress: { color: 'var(--primary)' },
    withApp(app) {
        return (
            <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
                <Tooltip.Provider delay={0}>
                    {app}
                    <Toaster richColors />
                </Tooltip.Provider>
            </ThemeProvider>
        );
    },
});
