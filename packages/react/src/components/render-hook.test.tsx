// @vitest-environment jsdom
import type { RenderHookComponent, RenderHookProps } from '@halogenhq/core';
import { moduleLoading, registerHalogenComponent } from '@halogenhq/core/registry';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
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
];

// A test stands in for the import of a module that isn't on disk.
vi.mock(import('@halogenhq/core/registry'), async (original) => ({ ...(await original()), moduleLoading: vi.fn() }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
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
    Promise.resolve({ default: ({ props }: RenderHookProps<{ text: string }>) => <p>{props.text}</p> }),
);

afterEach(cleanup);

describe('RenderHook', () => {
    it("renders the hook's components in order with their props, and tells an unregistered one", async () => {
        render(<RenderHook hook="sidebarNavEnd" />);
        expect(await screen.findByText('Old URLs redirect')).toBeTruthy();
        expect(screen.queryByText('Elsewhere')).toBeNull();
        expect(screen.getByRole('alert').textContent).toContain('RenderHookMissing');
    });

    it('renders a scoped component on the pages of its resources and of its page types alone', async () => {
        render(<RenderHook hook="pageHeaderHeadingAfter" />);
        expect(await screen.findByText('On the edit page of posts')).toBeTruthy();
        expect(screen.queryByText('On tags')).toBeNull();
        expect(screen.queryByText('On lists')).toBeNull();
    });

    it("waits for the module of a component that the page's modules didn't load, then draws it", async () => {
        let arrive = () => {};
        const loading = new Promise<void>((done) => (arrive = done));
        vi.mocked(moduleLoading).mockImplementation((name) => (name === 'RenderHookLate' ? loading : undefined));
        render(<RenderHook hook="contentAfter" />);
        expect(screen.queryByRole('alert')).toBeNull();

        registerHalogenComponent('RenderHookLate', () =>
            Promise.resolve({ default: () => <p>Arrived with its module</p> }),
        );
        // The page suspended inside `render`'s act, whose queue takes the retry.
        await act(async () => {
            arrive();
            await loading;
        });
        expect(await screen.findByText('Arrived with its module')).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('renders nothing for a hook without components', () => {
        const { container } = render(<RenderHook hook="loginFormAfter" />);
        expect(container.innerHTML).toBe('');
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
        ]);
    });
});
