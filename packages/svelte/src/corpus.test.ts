// @vitest-environment jsdom
import { runActions, runCorpus, runElements, runList, type Scene } from '@halogenhq/conformance';
import { router } from '@inertiajs/svelte';
import { cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, vi } from 'vitest';
import pkg from '../package.json' with { type: 'json' };
import { scenePage } from '../preview/scene-page';
import SceneView from '../preview/scene.svelte';
import { sceneView } from '../preview/scene-view';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

// Mounts each scene of `@halogenhq/conformance` with the components that the panel's pages draw it with, on a page of
// the panel without a server.
vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    const { default: Deferred } = await import('@/test/deferred.svelte');
    const { default: WhenVisible } = await import('@/test/when-visible.svelte');
    return { ...(await original<typeof import('@inertiajs/svelte')>()), usePage: () => page, Deferred, WhenVisible };
});

beforeEach(() => {
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => void vi.restoreAllMocks());

async function mount(scene: Scene, container: HTMLElement) {
    const View = await sceneView(scene);
    const { url, props } = scenePage(scene);
    Object.assign(page, { url, props });
    container.append(render(SceneView, { scene, View }).container);
    await tick();
    return cleanup;
}

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
runElements({ mount });
runList({ mount });
runActions({ mount });
