import '@halogenhq/core/fonts.css';
import '@/css/app.css';
import type { SelectOption } from '@halogenhq/core';
import type { Scene } from '@halogenhq/conformance';
import { HttpNetworkError } from '@inertiajs/core';
import { createInertiaApp, http, router } from '@inertiajs/react';
import { scenePage, SceneView } from './scene';

/*
 * The docs' preview frame: it draws the scene that a docs sample emits (`examples/shop/previews/<section>/<page>/<n>.json`
 * for the page's `n`th code block, which `examples/shop/tests/docs_previews.rs` writes), named by the frame's
 * `?scene=forms/text-input/3`, in the panel's stylesheet and fonts, light or dark as `?appearance=` says. Beside the
 * scene, the file holds the options that its selects load from their `fields/{field}/options` endpoint, which the
 * frame's HTTP client answers. Every preview of a page loads the same frame, so the browser fetches its scripts and
 * styles once and each frame adds only its scene's chunk.
 *
 * The page that embeds the frame talks to it with `postMessage`: the frame posts `{ halogenPreview: { height } }` each
 * time its content's height changes, and takes `{ halogenPreview: { appearance: 'light' | 'dark' } }` to switch theme.
 * Inertia's router owns the history of the frame's document, so the frame runs in an `<iframe>`, apart from the page's
 * own router and styles.
 */

/** A scene with the options of its selects that load theirs, by field. */
type PreviewScene = Scene & { options?: Record<string, SelectOption[]> };

const scenes = import.meta.glob<PreviewScene>('../../../examples/shop/previews/**/*.json', { import: 'default' });

type Message = { halogenPreview?: { appearance?: 'light' | 'dark' } };

const params = new URLSearchParams(location.search);
const load = scenes[`../../../examples/shop/previews/${params.get('scene')}.json`];
if (!load) throw new Error(`No docs preview is named ${params.get('scene')}`);

function appearance(theme: string | null | undefined) {
    document.documentElement.classList.toggle('dark', theme === 'dark');
}

appearance(params.get('appearance'));
window.addEventListener('message', ({ source, data }: MessageEvent<Message>) => {
    if (source === window.parent && data?.halogenPreview?.appearance) appearance(data.halogenPreview.appearance);
});

const scene = await load();

// A preview has no server: a sort, a filter or an action's visit stays on the page, a select's options come from the
// scene, and any other request fails as it does without a network.
router.on('before', () => false);
http.setClient({
    async request({ url, params }) {
        const field = /\/fields\/([^/]+)\/options$/.exec(url)?.[1];
        const options = field ? scene.options?.[decodeURIComponent(field)] : undefined;
        if (!options) throw new HttpNetworkError('A preview has no server', url);
        const search = String(params?.search ?? '').toLowerCase();
        const found = options.filter((option) => option.label.toLowerCase().includes(search));
        return { status: 200, headers: {}, data: JSON.stringify(found) };
    },
});
const { url, props } = scenePage(scene);

// The height is posted once the scene has rendered, so the page shows the frame at its full height.
await createInertiaApp({
    page: {
        component: 'Preview',
        url,
        props: { errors: {}, ...props },
        version: null,
        flash: {},
        rescuedProps: [],
        rememberedState: {},
    },
    resolve: () => () => <SceneView scene={scene} />,
});

new ResizeObserver(() => {
    const height = Math.ceil(document.documentElement.getBoundingClientRect().height);
    window.parent.postMessage({ halogenPreview: { height } }, '*');
}).observe(document.documentElement);
