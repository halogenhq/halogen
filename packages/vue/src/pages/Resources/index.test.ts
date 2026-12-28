// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import Index from '@/pages/Resources/Index.vue';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw';
import { layoutOf } from '@/test/layout';

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin' } });
});

afterEach(() => {
    cleanup();
});

const props = (simple: boolean) => ({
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
});

describe('Index', () => {
    it.each([false, true])(
        "ends the header with a New button as high as the header's other controls, with its icon (simple: %s)",
        async (simple) => {
            await render(() => layoutOf(Index, props(simple)).actions);
            const create = screen.getByRole('link', { name: 'New post' });
            expect(create.className.split(' ')).toContain('h-9');
            expect(create.querySelector('svg')).not.toBeNull();
        },
    );

    it('leaves the New button to the empty state of a resource with no record yet', async () => {
        const none = { data: [], current_page: 1 };
        const query = { search: null, searchColumns: {}, filters: {} };
        await render(() => layoutOf(Index, { ...props(false), records: none, query }).actions);
        expect(screen.queryByRole('link', { name: 'New post' })).toBeNull();
    });
});
