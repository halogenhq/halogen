import './css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import { ThemeProvider } from 'next-themes';
import type { ComponentType } from 'react';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';

const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx', { eager: true });

void createInertiaApp({
    resolve: (name) => {
        const page = pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`];
        if (!page) throw new Error(`Page not found: ${name}`);
        return page.default;
    },
    title: (title) => title,
    progress: { color: 'var(--primary)' },
    withApp(app) {
        return (
            <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
                <TooltipProvider>
                    {app}
                    <Toaster richColors />
                </TooltipProvider>
            </ThemeProvider>
        );
    },
});
