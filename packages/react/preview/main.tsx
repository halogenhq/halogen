import '@halogenhq/core/fonts.css';
import '@/css/app.css';
import { scenePage } from '@halogenhq/conformance/scene';
import { followPage, keepIconNodes, trackVisits } from '@halogenhq/core';
import { createInertiaApp, http, router } from '@inertiajs/react';
import { useEffect, type ReactNode } from 'react';
import { previewClient, type DocsPreview } from './client';
import { drawingsIn } from './drawings';
import { atRest } from './rest';
import { SceneView } from './scene';

/*
 * The docs' preview frame: it draws the frozen scene of a docs sample's region (`conformance/previews/<region>.json`,
 * which both implementations' samples are compared with), named by the frame's `?scene=forms/text-input/3`, in the panel's
 * stylesheet and fonts, light or dark as `?appearance=` says. Beside the
 * scene, the file holds the options that its selects load from their `fields/{field}/options` endpoint, which the
 * frame's HTTP client answers. Every preview of a page loads the same frame, so the browser fetches its scripts and
 * styles once and each frame adds only its scene's chunk.
 *
 * The page that embeds the frame talks to it with `postMessage`. The frame posts `{ halogenPreview: { height } }` each
 * time its content's height changes, and `{ halogenPreview: { ready: true } }` once, when the scene is at rest: drawn,
 * with everything it draws loaded, its toasts added, in its fonts, and with its transitions ended, such as a toast's
 * entry (`atRest`), so that the page can show a picture of the scene until then and swap in the frame with nothing left
 * to change. It takes `{ halogenPreview: { appearance: 'light' | 'dark' } }` to switch theme. Inertia's router owns the
 * history of the frame's document, so the frame runs in an `<iframe>`, apart from the page's own router and styles.
 */

const scenes = import.meta.glob<DocsPreview>('../../../conformance/previews/**/*.json', {
    import: 'default',
});

type Message = { halogenPreview?: { appearance?: 'light' | 'dark' } };

const params = new URLSearchParams(location.search);
const load = scenes[`../../../conformance/previews/${params.get('scene')}.json`];
if (!load) throw new Error(`No docs preview is named ${params.get('scene')}`);

function appearance(theme: string | null | undefined) {
    document.documentElement.classList.toggle('dark', theme === 'dark');
}

appearance(params.get('appearance'));
window.addEventListener('message', ({ source, data }: MessageEvent<Message>) => {
    if (source === window.parent && data?.halogenPreview?.appearance) appearance(data.halogenPreview.appearance);
});

const scene = await load();
keepIconNodes({ iconNodes: await drawingsIn(scene) });

router.on('before', () => false);
http.setClient(previewClient(scene));
trackVisits();
followPage();
const { url, props } = scenePage(scene);

let markRendered = () => {};
const rendered = new Promise<void>((resolve) => (markRendered = resolve));

// The effect runs once the scene's first render is committed.
function Rendered({ children }: { children: ReactNode }) {
    useEffect(() => markRendered(), []);
    return children;
}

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
    resolve: () => () => (
        <Rendered>
            <SceneView scene={scene} />
        </Rendered>
    ),
});

new ResizeObserver(() => {
    const height = Math.ceil(document.documentElement.getBoundingClientRect().height);
    window.parent.postMessage({ halogenPreview: { height } }, '*');
}).observe(document.documentElement);

await rendered;
await atRest();
window.parent.postMessage({ halogenPreview: { ready: true } }, '*');
