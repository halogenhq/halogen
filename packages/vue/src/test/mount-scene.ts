import { isScene, type Scene } from '@halogenhq/conformance';
import { scenePage } from '@halogenhq/conformance/scene';
import { router } from '@inertiajs/vue3';
import { afterEach, beforeEach, vi } from 'vitest';
import { h, type FunctionalComponent } from 'vue';
import SceneView from '../../preview/scene-view.vue';
import IdlePrompt from '@/components/idle-prompt.vue';
import LeavePrompt from '@/components/leave-prompt.vue';
import PasswordConfirmationPrompt from '@/components/password-confirmation-prompt.vue';
import { toaster } from '@/components/toaster.vue';
import Toasts from '@/components/toasts.vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';

vi.mock('@inertiajs/vue3', async (original) => {
    const { page } = await import('@/test/page');
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    const WhenVisible: FunctionalComponent = (_, { slots }) => slots.fallback?.();
    // Its next page comes from the server.
    const InfiniteScroll: FunctionalComponent<{ as?: string }> = ({ as = 'div' }, { slots }) =>
        h(as, slots.default?.({}));
    InfiniteScroll.props = ['as'];
    // A deferred prop shows once the page has it, which a scene gives it from the start.
    const Deferred: FunctionalComponent<{ data: string }> = ({ data }, { slots }) =>
        (page.props as Record<string, unknown>)[data] === undefined ? slots.fallback?.() : slots.default?.({});
    Deferred.props = ['data'];
    return {
        ...(await original<typeof import('@inertiajs/vue3')>()),
        usePage: () => page,
        WhenVisible,
        InfiniteScroll,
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

// The Vue renderer's binding of `@halogenhq/conformance`: it mounts each scene with the components that the panel's
// pages draw it with (`preview/scene-view.vue`), beside the app's toasts and prompts, on a page without a server. A
// notification's scene has its own toaster, which the app's would double.
export async function mount(scene: Scene, container: HTMLElement) {
    const { component, url, props, flash } = scenePage(scene);
    showPage(url, props);
    Object.assign(page, { component, flash });
    const hasToaster = isScene(scene, 'notification');
    const parts = () => [
        h(SceneView, { scene }),
        hasToaster ? null : h(Toasts),
        h(IdlePrompt),
        h(LeavePrompt),
        h(PasswordConfirmationPrompt),
    ];
    await render(parts, container);
    return () => {
        toaster.dismiss();
        cleanup();
    };
}
