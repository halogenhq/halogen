import './css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import type { ComponentType } from 'react';

const pages = import.meta.glob<{ default: ComponentType<any> }>('./pages/**/*.tsx', { eager: true });

void createInertiaApp({
    resolve: (name) => {
        const page = pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`];
        if (!page) throw new Error(`Halogen page not found: ${name}`);
        return page.default;
    },
    title: (title) => (title ? `${title} · Admin` : 'Admin'),
    progress: { color: '#4f46e5' },
});
