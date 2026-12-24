import { keepPageIconNodes, registerCatalog, type Catalog, type PageComponent } from '@halogenhq/core';
import type { InertiaAppSSRResponse, Page, SharedPageProps } from '@inertiajs/core';
import { createInertiaApp } from '@inertiajs/svelte';
import createServer from '@inertiajs/svelte/server';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { render as renderToString } from 'svelte/server';
import PanelApp from '@/components/panel-app.svelte';
import { drawnBy, loadParts } from '@/lib/lazy';
import { appOptions, drawnParts, halogenPage } from '@/lib/panel-app';
import { providePanel } from '@/lib/panel-context.svelte';

// What `halogen:ssr` writes beside this file: the messages at each `panel.catalogUrl`, and the asset version of each
// panel that the server renders.
type Panels = { messages: Record<string, Catalog>; versions: string[] };

// The backends ask for these alone. The guest pages hold a password or a secret, and the error page shows without this
// server.
const PAGES: PageComponent[] = [
    'Halogen/Dashboard',
    'Halogen/Pages/Show',
    'Halogen/Resources/Index',
    'Halogen/Resources/Create',
    'Halogen/Resources/Edit',
    'Halogen/Resources/View',
    'Halogen/Resources/Related',
    'Halogen/Activity/Index',
];

type Draw = (page: Page<SharedPageProps>) => Promise<InertiaAppSSRResponse>;
type Started = { draw: Draw; panels: Panels };

let started: Promise<Started> | undefined;

async function start(): Promise<Started> {
    const panels: Panels = JSON.parse(readFileSync(join(import.meta.dirname, 'halogen.json'), 'utf8'));
    for (const [url, messages] of Object.entries(panels.messages)) registerCatalog(url, messages);
    await Promise.all(PAGES.map(halogenPage));
    await loadParts(() => true);
    // By the page that drew them.
    const parts = new WeakMap<object, string[]>();
    const draw = (await createInertiaApp({
        ...appOptions,
        resolve: async (name, page) => {
            if (page) keepPageIconNodes(page.props);
            return halogenPage(name);
        },
        // Inertia keeps the page in its module, so one page renders at a time: Svelte does so once its `body` is read.
        setup: ({ App, props }) => {
            const [rendered, names] = drawnBy(() => {
                const { head, body } = renderToString(PanelApp, { props: { App, props }, context: providePanel() });
                return { head, body };
            });
            parts.set(props.initialPage, names);
            return rendered;
        },
    })) as unknown as Draw;
    return {
        draw: async (page) => {
            const { head, body } = await draw(page);
            return { head, body: body + drawnParts(parts.get(page) ?? []) };
        },
        panels,
    };
}

// `null` leaves the page to the browser: a page that the server doesn't render, one of another build than this file's,
// or one whose render fails. The log names the component and the place, never the message, which may quote the page's
// data.
export async function render(page: Page<SharedPageProps>): Promise<InertiaAppSSRResponse | null> {
    if (!PAGES.includes(page.component as PageComponent)) return null;
    const { draw, panels } = await (started ??= start());
    if (
        !panels.versions.includes(String(page.version)) ||
        !Object.hasOwn(panels.messages, page.props.panel.catalogUrl)
    ) {
        console.error('halogen: the panel has changed since `halogen:ssr` ran, so the browser draws its pages.');
        return null;
    }
    try {
        return await draw(page);
    } catch (error) {
        const { name, message, stack = '' } = error instanceof Error ? error : new Error();
        const place = stack.replace(message, '');
        console.error(`halogen: ${page.component} failed to render on the server (${name}).`, place);
        return null;
    }
}

// Inertia's server for `render`, at the address that both frameworks ask. It answers any caller, so it listens on this
// machine alone unless `host` says otherwise.
export async function serve({ host = '127.0.0.1', port = 13714 } = {}): Promise<void> {
    await (started ??= start());
    createServer(render as Parameters<typeof createServer>[0], { host, port });
}
