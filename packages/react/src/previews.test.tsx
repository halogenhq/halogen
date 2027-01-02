// @vitest-environment jsdom
import { isScene, scenePage, type DashboardScene, type Scene, type ScenePage } from '@halogenhq/conformance/scene';
import { http, router } from '@inertiajs/react';
import { act, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { previewClient, type DocsPreview } from '../preview/client';
import { atRest } from '../preview/rest';
import { SceneView } from '../preview/scene';

// Both Shops compare their sample builders with these frozen scenes.
const scenes = import.meta.glob<DocsPreview>('../../../conformance/previews/**/*.json', {
    eager: true,
    import: 'default',
});

// The components read the scene's page through `usePage`.
const page: ScenePage = { component: 'Halogen/Dashboard', url: '/admin', props: {}, flash: {} };

// As the conformance binding (`corpus.test.tsx`) mounts a scene: on a page without a server or a document title.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
    Head: () => null,
    Deferred: ({ data, children, fallback }: { data: string; children: ReactNode; fallback: ReactNode }) =>
        page.props[data] === undefined ? fallback : children,
}));

// The code that `toast()` waits for before it adds a toast, which a test holds back to load late.
const toastCode = vi.hoisted(() => ({ loaded: Promise.resolve() }));
vi.mock('@/lib/toast', async (original) => {
    const module = await original<typeof import('@/lib/toast')>();
    return {
        ...module,
        toast: async (...args: Parameters<typeof module.toast>) => {
            await toastCode.loaded;
            return module.toast(...args);
        },
    };
});

beforeEach(() => {
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch', 'post'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    toastCode.loaded = Promise.resolve();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

it('has the scenes of the docs pages that show a preview', () => {
    expect(Object.keys(scenes).length).toBeGreaterThan(0);
});

it.each(Object.entries(scenes))('draws %s with no unknown component and no error', async (_, scene) => {
    const errors = vi.spyOn(console, 'error');
    vi.spyOn(http, 'getClient').mockReturnValue(previewClient(scene));
    Object.assign(page, scenePage(scene));
    const { unmount } = await act(async () => render(<SceneView scene={scene} />));
    // Let lazy components finish importing before checking the content, especially the first chart.
    await act(() => vi.dynamicImportSettled());
    // An icon alone has a name in place of text.
    await waitFor(() => expect(document.body.textContent || screen.queryAllByRole('img')).not.toHaveLength(0));
    expect(document.body.textContent).not.toContain(translations['forms.unknown_component']);
    if (isScene(scene, 'action')) {
        for (const action of scene.actions) {
            if ('group' in action || action.name !== scene.open || !action.extraFooterActions?.length) continue;
            const modal = within(await screen.findByRole('dialog'));
            for (const footer of action.extraFooterActions) {
                expect(await modal.findByRole('button', { name: footer.label })).not.toBeNull();
            }
        }
    }
    expect(errors).not.toHaveBeenCalled();
    act(unmount);
});

it('starts the gift wrap preview checked without an order', async () => {
    const scene = scenes['../../../conformance/previews/forms/toggle/checkbox-3.json'];
    Object.assign(page, scenePage(scene));
    const { unmount } = render(<SceneView scene={scene} />);
    const checkbox = await screen.findByRole('checkbox', { name: 'Gift wrap' });
    expect(checkbox.getAttribute('aria-checked')).toBe('true');
    unmount();
});

it('opens the restock preview with the footer action its record allows', async () => {
    const scene = scenes['../../../conformance/previews/actions/modals/6.json'];
    Object.assign(page, scenePage(scene));
    vi.spyOn(http, 'getClient').mockReturnValue(previewClient(scene));
    const { unmount } = render(<SceneView scene={scene} />);
    const modal = within(await screen.findByRole('dialog'));
    await modal.findByRole('button', { name: 'Restock and activate' });
    expect(modal.getByRole('button', { name: 'Add to stock' })).toBeTruthy();
    expect(modal.getByLabelText('Units received', { exact: false })).toBeTruthy();
    unmount();
});

it("shows the actions of a dashboard's header", async () => {
    const { dashboard } = scenes['../../../conformance/previews/widgets/dashboards/1.json'] as DashboardScene;
    const headerActions = [{ name: 'archive', label: 'Archive', requiresConfirmation: false }];
    const scene: Scene = { dashboard: { ...dashboard, widgets: [], headerActions }, data: {} };
    Object.assign(page, scenePage(scene));
    const { unmount } = render(<SceneView scene={scene} />);
    expect(await screen.findByRole('button', { name: 'Archive' })).toBeTruthy();
    unmount();
});

it.each([
    ['peek', 'ethan.carter@example.com'],
    ['peek-with', '+1 212 555 0134'],
])("answers a list's %s with the related record", async (name, shown) => {
    const scene = scenes[`../../../conformance/previews/tables/relationship-columns/${name}.json`];
    Object.assign(page, scenePage(scene));
    vi.spyOn(http, 'getClient').mockReturnValue(previewClient(scene));
    const { unmount } = render(<SceneView scene={scene} />);
    expect(await screen.findByText(shown)).toBeTruthy();
    unmount();
});

// Reports a target as soon as it is watched, as the browser does for one that it draws, and returns what reports each
// again, as when it changes size.
function watchResizes(): Map<Element, () => void> {
    const watched = new Map<Element, () => void>();
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(private callback: ResizeObserverCallback) {}
            observe(target: Element) {
                const report = () => this.callback([{ target } as ResizeObserverEntry], this as ResizeObserver);
                watched.set(target, report);
                report();
            }
            unobserve() {}
            disconnect() {}
        },
    );
    return watched;
}

it('sizes a toast scene to its toasts at rest while they still grow in', async () => {
    watchResizes();
    // jsdom lays nothing out: a toast's content is 60px tall, and its box has grown to 32px of that as it enters.
    vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(60);
    vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(32);
    const scene: Scene = { toasts: [{ status: 'success', title: 'Saved' }] };
    Object.assign(page, scenePage(scene));
    const { container, unmount } = await act(async () => render(<SceneView scene={scene} />));
    // The toast's height and the gaps of `bottom-4` and `top-4` between it and the edges of the frame.
    await waitFor(() => expect(container.querySelector<HTMLElement>(':scope > div')?.style.height).toBe('92px'));
    act(unmount);
});

it('sizes a toast scene to its toasts again when their content changes size after the first measure', async () => {
    const watched = watchResizes();
    const contentHeight = vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(60);
    const scene: Scene = { toasts: [{ status: 'success', title: 'Saved' }] };
    Object.assign(page, scenePage(scene));
    const { container, unmount } = await act(async () => render(<SceneView scene={scene} />));
    const box = () => container.querySelector<HTMLElement>(':scope > div')?.style.height;
    await waitFor(() => expect(box()).toBe('92px'));
    // A font that loads, or a narrower frame, wraps the toast's text onto another line, with no change to the toaster's
    // elements: only the parts of the toast's content change size.
    contentHeight.mockReturnValue(80);
    const parts = [...watched].filter(([target]) => target.parentElement?.dataset.slot === 'toast-content');
    expect(parts).not.toHaveLength(0);
    act(() => parts.forEach(([, report]) => report()));
    expect(box()).toBe('112px');
    act(unmount);
});

it('is at rest only once its last button is pressed and what that opens shows', async () => {
    watchResizes();
    // jsdom has no layout to tell a hidden element by.
    HTMLElement.prototype.checkVisibility ??= () => true;
    const scene = scenes['../../../conformance/previews/tables/filters/select-filter-3.json'];
    Object.assign(page, scenePage(scene));
    vi.spyOn(http, 'getClient').mockReturnValue(previewClient(scene));
    const { unmount } = await act(async () => render(<SceneView scene={scene} />));
    const frame = { fonts: { status: 'loaded' }, getAnimations: () => [] } as unknown as Document;
    let options: number | undefined;
    void atRest(frame).then(() => (options = screen.queryAllByRole('option').length));
    await vi.waitFor(() => expect(options).toBeDefined(), { timeout: 8000 });
    expect(options).toBeGreaterThan(0);
    act(unmount);
}, 10_000);

describe('atRest', () => {
    // `running` until its `end`, which an endless animation never reaches.
    function animation(endTime: number) {
        let end = () => {};
        const playing = {
            playState: 'running',
            effect: { getComputedTiming: () => ({ endTime }) },
            finished: new Promise<void>((resolve) => (end = resolve)),
            end() {
                playing.playState = 'finished';
                end();
            },
        };
        return playing;
    }

    beforeEach(() => {
        vi.stubGlobal('requestAnimationFrame', (drawn: FrameRequestCallback) => setTimeout(drawn, 0));
    });

    it('waits for what loads, for the fonts, and for the animations that end, which can start one another', async () => {
        let loadFonts = () => {};
        const fonts = { status: 'loaded', ready: new Promise<void>((resolve) => (loadFonts = resolve)) };
        let loadChunk = () => {};
        const chunk = new Promise<void>((resolve) => (loadChunk = resolve));
        let chunkLoading = true;
        const timeline = {};
        const spinner = { ...animation(Infinity), timeline };
        const scrolled = { ...animation(100), timeline: {} };
        const entry = Object.assign(animation(300), { timeline });
        const animations = vi.fn(() => [spinner, scrolled]);
        const document = { fonts, timeline, getAnimations: animations } as unknown as Document;
        let rested = false;
        void atRest(document, () => (chunkLoading ? chunk : undefined)).then(() => (rested = true));

        await vi.waitFor(() => expect(animations).toHaveBeenCalled());
        // The field's chunk draws text in a font that loads, and a toast that enters. The spinner never stops, nor does a
        // fade that follows the scroll.
        fonts.status = 'loading';
        animations.mockReturnValue([spinner, scrolled, entry]);
        chunkLoading = false;
        loadChunk();
        await new Promise((drawn) => setTimeout(drawn, 20));
        expect(rested).toBe(false);
        fonts.status = 'loaded';
        loadFonts();
        await new Promise((drawn) => setTimeout(drawn, 20));
        expect(rested).toBe(false);
        entry.end();
        await vi.waitFor(() => expect(rested).toBe(true));
    });

    it('waits for a toast scene to add its toasts, whose code loads late', async () => {
        let loadToastCode = () => {};
        toastCode.loaded = new Promise<void>((resolve) => (loadToastCode = resolve));
        const scene: Scene = { toasts: [{ status: 'success', title: 'Scheduled.' }] };
        Object.assign(page, scenePage(scene));
        const { unmount } = await act(async () => render(<SceneView scene={scene} />));
        // jsdom loads no font and runs no animation, so only what loads keeps the scene from rest.
        const frame = { fonts: { status: 'loaded' }, getAnimations: () => [] } as unknown as Document;
        let shownAtRest: boolean | undefined;
        void atRest(frame).then(() => (shownAtRest = document.body.textContent?.includes('Scheduled.')));

        await new Promise((drawn) => setTimeout(drawn, 20));
        expect(shownAtRest).toBeUndefined();
        await act(async () => loadToastCode());
        await vi.waitFor(() => expect(shownAtRest).toBe(true));
        act(unmount);
    });
});
