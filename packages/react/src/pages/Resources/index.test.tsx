// @vitest-environment jsdom
import type { SharedProps } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Index from '@/pages/Resources/Index';
import { english } from '@/test/catalog';

type LayoutArgs = Parameters<typeof Index.layout>[0];

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.mocked(usePage).mockRestore();
});

const props = (simple: boolean) =>
    ({
        panel: { path: '/admin', locale: 'en', catalogUrl: english },
        resource: {
            slug: 'posts',
            modelLabel: 'post',
            navigationLabel: 'Posts',
            breadcrumbs: [],
            table: { filters: [], importer: null, exporter: null },
        },
        canCreate: true,
        headerActions: [],
        actionStates: {},
        simple,
    }) as unknown as LayoutArgs & SharedProps;

describe('Index', () => {
    it.each([false, true])(
        "ends the header with a New button as high as the header's other controls, with its icon (simple: %s)",
        (simple) => {
            const [, layout] = Index.layout(props(simple));
            render(<>{layout.actions}</>);
            const create = screen.getByRole('link', { name: 'New post' });
            expect(create.className.split(' ')).toContain('h-9');
            expect(create.querySelector('svg')).not.toBeNull();
        },
    );

    it('leaves the New button to the empty state of a resource with no record yet', () => {
        const none = { data: [], current_page: 1 };
        const query = { search: null, searchColumns: {}, filters: {} };
        const [, layout] = Index.layout({ ...props(false), records: none, query } as unknown as LayoutArgs &
            SharedProps);
        render(<>{layout.actions}</>);
        expect(screen.queryByRole('link', { name: 'New post' })).toBeNull();
    });

    it("titles a lens's page by the lens, under the resource's list", () => {
        const { resource, ...page } = props(false);
        const heading = { title: 'Top posts', breadcrumb: 'Top posts' };
        const breadcrumbs = [{ title: 'Posts', url: '/admin/posts' }];
        const lens = { ...resource, lens: 'top-posts', breadcrumbs };
        const [, layout] = Index.layout({ ...page, resource: lens, heading });
        expect(layout.title).toBe('Top posts');
        expect(layout.breadcrumbs).toEqual([{ title: 'Posts', href: '/admin/posts' }, { title: 'Top posts' }]);
    });
});
