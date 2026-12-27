import { hasToasts, subscribeToToasts, visitOptions } from '@halogenhq/core';
import { useSyncExternalStore, type ComponentType, type ReactElement } from 'react';
import { IdlePrompt } from '@/components/idle-prompt';
import { LeavePrompt } from '@/components/leave-prompt';
import { PasswordConfirmationPrompt } from '@/components/password-confirmation-prompt';
import { Suspense } from '@/components/suspense';
import { lazyExport, loadParts } from '@/lib/lazy';
import { isHalogenPage, pages } from '@/lib/pages';

const loaded = new Map<string, ComponentType>();

// `name` is such as `Halogen/Resources/Index`. A page that has loaded comes without another `import()`, which the
// browser answers in a later task: the answer of a reload that lands before it would take the place of a visit that
// changes the page's URL or props, as Inertia keeps the last page that it is given.
export async function halogenPage(name: string): Promise<ComponentType> {
    const made = loaded.get(name);
    if (made) return made;
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    const page: { default: ComponentType<never> } = await pages[name]();
    loaded.set(name, page.default as ComponentType);
    return page.default as ComponentType;
}

const PARTS = 'halogen-parts';

// What the server adds to a page for `loadPage`: the names of the lazy components that it drew.
export const drawnParts = (names: string[]) =>
    `<script type="application/json" id="${PARTS}">${JSON.stringify(names)}</script>`;

// In the browser, with the code of what the server drew on the first page. React takes over a part whose code is on its
// way only once it has arrived: until then it loses what the user does there, and puts the part's placeholder back when
// something around it changes.
export async function loadPage(name: string): Promise<ComponentType> {
    const component = await halogenPage(name);
    const script = document.getElementById(PARTS);
    if (script) {
        script.remove();
        const drawn = new Set<string>(JSON.parse(script.textContent ?? '[]'));
        // A part whose code fails to load shows it in its place, as on any page.
        await loadParts((part) => drawn.has(part)).catch(() => {});
    }
    return component;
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
            <LeavePrompt />
            <IdlePrompt />
            <PasswordConfirmationPrompt />
        </>
    ),
};
