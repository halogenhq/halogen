import { visitOptions, type PageComponent } from '@halogenhq/core';
import type { Component } from 'svelte';
import { loadParts } from '@/lib/lazy';
import { isHalogenPage, pages } from '@/lib/pages';

// A page's component, and the `layout` that its module exports.
export type PageModule = { default: Component<any>; layout?: (props: any) => unknown };

const loaded = new Map<PageComponent, PageModule>();

// `name` is such as `Halogen/Resources/Index`. A page that has loaded comes without another `import()`, which the
// browser answers in a later task: the answer of a reload that lands before it would take the place of a visit that
// changes the page's URL or props, as Inertia keeps the last page that it is given.
export async function halogenPage(name: string): Promise<PageModule> {
    if (!isHalogenPage(name)) throw new Error(`Page not found: ${name}`);
    const made = loaded.get(name);
    if (made) return made;
    const page: PageModule = await pages[name]();
    loaded.set(name, page);
    return page;
}

const PARTS = 'halogen-parts';

// What the server adds to a page for `loadPage`: the names of the lazy parts that it drew.
export const drawnParts = (names: string[]) =>
    `<script type="application/json" id="${PARTS}">${JSON.stringify(names)}</script>`;

// In the browser, with the code of what the server drew on the first page. Svelte takes over the markup of a part whose
// code is there, and would draw the others again.
export async function loadPage(name: string): Promise<PageModule> {
    const page = await halogenPage(name);
    const script = document.getElementById(PARTS);
    if (script) {
        script.remove();
        const drawn = new Set<string>(JSON.parse(script.textContent ?? '[]'));
        // A part whose code fails to load shows it in its place, as on any page.
        await loadParts((part) => drawn.has(part)).catch(() => {});
    }
    return page;
}

// What the browser (`app.ts`) and the server (`ssr.ts`) both start Inertia with, since the browser takes over the tree
// that the server rendered.
export const appOptions = { defaults: { visitOptions } };
