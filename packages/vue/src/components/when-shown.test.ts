// @vitest-environment jsdom
import { router } from '@inertiajs/vue3';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { after } from '@/test/after';
import WhenShown from '@/components/when-shown.vue';

// What the observer reports at once, oldest first, as a busy page does when its layout moves twice before it runs.
let report: (...shown: boolean[]) => void;

beforeEach(() => {
    vi.stubGlobal(
        'IntersectionObserver',
        class {
            observe = vi.fn();
            disconnect = vi.fn();
            constructor(callback: IntersectionObserverCallback) {
                report = (...shown) =>
                    callback(
                        shown.map((isIntersecting) => ({ isIntersecting }) as IntersectionObserverEntry),
                        this as never,
                    );
            }
        },
    );
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

async function renderWidget() {
    const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
    await render(() =>
        h(WhenShown, { prop: 'widget:new-subscribers', fallback: h('p', null, 'Loading') }, () =>
            h('p', null, 'Loaded'),
        ),
    );
    return reload;
}

it('loads its prop when the last change that the observer reports shows it', async () => {
    const reload = await renderWidget();
    await after(() => report(false, true));
    expect(reload).toHaveBeenCalledOnce();
    expect(reload.mock.calls[0][0]).toMatchObject({ only: ['widget:new-subscribers'] });
});

it('waits when the last change that the observer reports hides it', async () => {
    const reload = await renderWidget();
    await after(() => report(true, false));
    expect(reload).not.toHaveBeenCalled();
});
