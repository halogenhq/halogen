// @vitest-environment jsdom
import type { RenderHookComponent, RenderHookProps } from '@halogenhq/core';
import { moduleLoading, registerHalogenComponent } from '@halogenhq/core/registry';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { after } from '@/test/after';
import { RenderHook, renderHooksOn } from '@/components/render-hook';
import { english } from '@/test/catalog';

const renderHooks: RenderHookComponent[] = [
    { hook: 'sidebarNavEnd', component: 'RenderHookNotice', props: { text: 'Old URLs redirect' } },
    { hook: 'contentBefore', component: 'RenderHookNotice', props: { text: 'Elsewhere' } },
    { hook: 'sidebarNavEnd', component: 'RenderHookMissing', props: null },
    {
        hook: 'pageHeaderHeadingAfter',
        component: 'RenderHookNotice',
        props: { text: 'On the edit page of posts' },
        resources: ['posts'],
        pages: ['Halogen/Resources/Edit'],
    },
    { hook: 'pageHeaderHeadingAfter', component: 'RenderHookNotice', props: { text: 'On tags' }, resources: ['tags'] },
    { hook: 'contentAfter', component: 'RenderHookLate', props: null },
    {
        hook: 'pageHeaderHeadingAfter',
        component: 'RenderHookNotice',
        props: { text: 'On lists' },
        pages: ['Halogen/Resources/Index'],
    },
    { hook: 'bodyEnd', component: 'RenderHookNotice', props: { text: 'At the end' } },
];

// A test stands in for the import of a module that isn't on disk.
vi.mock(import('@halogenhq/core/registry'), async (original) => ({ ...(await original()), moduleLoading: vi.fn() }));

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({
        component: 'Halogen/Resources/Edit',
        props: {
            panel: {
                locale: 'en',
                catalogUrl: english,
                renderHooks,
                assetModules: [{ url: '/vendor/late/late.js', components: ['RenderHookLate'] }],
            },
            resource: { slug: 'posts' },
        },
    }),
}));

registerHalogenComponent('RenderHookNotice', () =>
    Promise.resolve({ default: ({ props }: RenderHookProps<{ text: string }>) => h('p', null, props.text) }),
);

afterEach(cleanup);

describe('RenderHook', () => {
    it("waits for the module of a component that the page's modules didn't load, then draws it", async () => {
        let arrive = () => {};
        const loading = new Promise<void>((done) => (arrive = done));
        vi.mocked(moduleLoading).mockImplementation((name) => (name === 'RenderHookLate' ? loading : undefined));
        await after(async () => {
            await render(() => h(RenderHook, { hook: 'contentAfter' }));
        });
        expect(screen.queryByRole('alert')).toBeNull();

        registerHalogenComponent('RenderHookLate', () =>
            Promise.resolve({ default: () => h('p', null, 'Arrived with its module') }),
        );
        await after(async () => {
            arrive();
            await loading;
        });
        expect(await screen.findByText('Arrived with its module')).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('spaces what a place holds, except outside the layout', async () => {
        const { container } = await render(() => h(RenderHook, { hook: 'contentBefore' }));
        const notice = await screen.findByText('Elsewhere');
        const box = container.querySelector('[data-slot="render-hook"]')!;
        expect(box.className.split(' ')).toContain('gap-3');
        expect(box.contains(notice)).toBe(true);
        cleanup();
        const end = await render(() => h(RenderHook, { hook: 'bodyEnd' }));
        await screen.findByText('At the end');
        expect(end.container.querySelector('[data-slot="render-hook"]')).toBeNull();
    });
});

describe('renderHooksOn', () => {
    it('names the components of every hook on a page, which the page waits for as it loads (UX-051)', () => {
        const page = {
            component: 'Halogen/Resources/Edit',
            props: { panel: { renderHooks }, resource: { slug: 'posts' } },
        } as unknown as Parameters<typeof renderHooksOn>[0];
        expect(renderHooksOn(page)).toEqual([
            renderHooks[0],
            renderHooks[1],
            renderHooks[2],
            renderHooks[3],
            renderHooks[5],
            renderHooks[7],
        ]);
    });
});
