// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';
import { createSSRApp, defineAsyncComponent, defineComponent, h, nextTick, ref, Suspense } from 'vue';
import { renderToString } from 'vue/server-renderer';
import { useBrowserState, useIsHydrated } from '@/lib/use-hydrated';

const later = () => new Promise((resolve) => setTimeout(resolve, 10));

const seen: string[] = [];
const Part = defineComponent({
    props: { name: { type: String, required: true } },
    setup({ name }) {
        const hydrated = useIsHydrated();
        const state = useBrowserState(
            () => 'server',
            () => 'browser',
        );
        return () => {
            seen.push(`${name} ${hydrated.value} ${state.value}`);
            return h('p', state.value);
        };
    },
});

it("draws the server's markup first, in a part that loads after the page has mounted too", async () => {
    const more = ref(false);
    const page = () => {
        const Late = defineAsyncComponent(() => later().then(() => Part));
        return createSSRApp(() =>
            h('div', [
                h(Part, { name: 'page' }),
                h(Suspense, () => h(Late, { name: 'late' })),
                more.value && h(Part, { name: 'new' }),
            ]),
        );
    };
    // A server has no window.
    const { window } = globalThis;
    Reflect.deleteProperty(globalThis, 'window');
    const html = await renderToString(page());
    globalThis.window = window;
    expect(html).toContain('<p>server</p>');

    document.body.innerHTML = `<main>${html}</main>`;
    seen.length = 0;
    page().mount('main');
    await vi.waitFor(() => expect(seen).toContain('late true browser'));
    more.value = true;
    await nextTick();
    expect(seen).toEqual([
        'page false server',
        'page true browser',
        'late false server',
        'late true browser',
        'new true browser',
    ]);
});
