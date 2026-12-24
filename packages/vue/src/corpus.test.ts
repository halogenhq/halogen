// @vitest-environment jsdom
import { runActions, runCorpus, runElements, runList, type Scene } from '@halogenhq/conformance';
import { router } from '@inertiajs/vue3';
import { afterEach, beforeEach, vi } from 'vitest';
import { h, nextTick, type FunctionalComponent } from 'vue';
import pkg from '../package.json' with { type: 'json' };
import { scenePage } from '../preview/scene-page';
import SceneView from '../preview/scene-view.vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';

// Mounts each scene of `@halogenhq/conformance` with the components that the panel's pages draw it with, on a page of
// the panel without a server.
vi.mock('@inertiajs/vue3', async (original) => {
    const { page } = await import('@/test/page');
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    const WhenVisible: FunctionalComponent = (_, { slots }) => slots.fallback?.();
    // A deferred prop shows once the page has it, which a scene gives it from the start.
    const Deferred: FunctionalComponent<{ data: string }> = ({ data }, { slots }) =>
        (page.props as Record<string, unknown>)[data] === undefined ? slots.fallback?.() : slots.default?.({});
    Deferred.props = ['data'];
    return {
        ...(await original<typeof import('@inertiajs/vue3')>()),
        usePage: () => page,
        WhenVisible,
        Head: () => null,
        Deferred,
    };
});

beforeEach(() => {
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    vi.restoreAllMocks();
});

async function mount(scene: Scene, container: HTMLElement) {
    const { url, props } = scenePage(scene);
    showPage(url, props);
    const drawn = await render(() => h(SceneView, { scene }));
    container.append(drawn.container);
    await nextTick();
    return cleanup;
}

runCorpus({ mount, lucide: pkg.dependencies['@lucide/vue'] });
runElements({ mount });
runList({ mount });
runActions({ mount });
