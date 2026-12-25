// @vitest-environment jsdom
import { createSelection } from '@halogenhq/core/table';
import type { TableQuery } from '@halogenhq/core';
import { afterEach, expect, it, vi } from 'vitest';
import { createSSRApp, defineComponent, h, Suspense, type App } from 'vue';
import { renderToString } from 'vue/server-renderer';
import { lazyPart } from '@/lib/lazy';
import { useSnapshot } from '@/lib/use-snapshot';

let app: App | undefined;
afterEach(() => {
    app?.unmount();
    vi.restoreAllMocks();
});

it('hydrates a part whose code comes after its session has changed as the server drew it, then shows the change', async () => {
    const query = { search: null, searchColumns: {}, filters: {}, tab: null } as unknown as TableQuery;
    const newSelection = () => createSelection({ query, rows: ['1'] });
    const Count = defineComponent({
        props: { selection: { type: Object, required: true } },
        setup({ selection }) {
            const count = useSnapshot(selection as ReturnType<typeof newSelection>, ({ keys }) => keys.size);
            return () => h('p', count.value > 0 ? [h('b', `${count.value} selected`)] : []);
        },
    });
    const page = (selection: ReturnType<typeof newSelection>, code: Promise<unknown>) => {
        const Late = lazyPart(() => code.then(() => ({ default: Count })));
        return createSSRApp(() =>
            h('div', [h(Count, { selection }), h(Suspense, () => h(Late as typeof Count, { selection }))]),
        );
    };
    const html = await renderToString(page(newSelection(), Promise.resolve()));
    expect(html).toContain('<p></p><p></p>');

    const problems = vi.spyOn(console, 'error').mockImplementation(() => {});
    const warnings = vi.spyOn(console, 'warn').mockImplementation(() => {});
    document.body.innerHTML = `<main>${html}</main>`;
    const [, drawn] = document.querySelectorAll('p');
    const selection = newSelection();
    let arrive = () => {};
    app = page(selection, new Promise<void>((resolve) => (arrive = resolve)));
    app.mount('main');
    selection.toggle('1', true);
    await vi.waitFor(() => expect(document.querySelectorAll('b')).toHaveLength(1));
    arrive();
    await vi.waitFor(() => expect(document.querySelectorAll('b')).toHaveLength(2));
    expect(document.querySelectorAll('p')[1]).toBe(drawn);
    expect(problems).not.toHaveBeenCalled();
    expect(warnings).not.toHaveBeenCalled();
});
