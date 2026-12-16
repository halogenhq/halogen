import { hasToasts, subscribeToToasts, visitOptions } from '@halogenhq/core';
import { useSyncExternalStore, type ComponentType, type ReactElement } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';
import { isHalogenPage, pages } from '@/lib/pages';

// `name` is such as `Halogen/Resources/Index`.
export async function halogenPage(name: string): Promise<ComponentType> {
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    return (await pages[name]()).default as ComponentType;
}

const Toaster = lazyExport(() => import('@/components/toaster'), 'Toaster');

// The `Toaster` mounts with the first toast (`requestToaster`).
function Toasts() {
    const shown = useSyncExternalStore(subscribeToToasts, hasToasts, () => false);
    return shown ? (
        <Suspense>
            <Toaster />
        </Suspense>
    ) : null;
}

// What the browser (`app.tsx`) and the server (`ssr.ts`) both start Inertia with, since the browser takes over the tree
// that the server rendered.
export const appOptions = {
    title: (title: string) => title,
    strictMode: true,
    defaults: { visitOptions },
    withApp: (app: ReactElement) => (
        <>
            {app}
            <Toasts />
        </>
    ),
};
