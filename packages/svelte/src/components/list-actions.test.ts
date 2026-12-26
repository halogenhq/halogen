// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { afterEach, expect, it } from 'vitest';
import ListActions from '@/components/list-actions.svelte';

import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';

afterEach(cleanup);

const none = { data: [], current_page: 1 };

it.each([
    ['ends the header', { ...none, data: [{ id: 1 }] }, 1],
    ['stands in the empty state, not in the header, of a resource with no record yet', none, 0],
])('The New button %s', async (_, records, shown) => {
    showPage('/admin/posts', {
        panel: { path: '/admin' },
        resource: { slug: 'posts', modelLabel: 'post', table: { filters: [] } },
        records,
        query: { search: null, searchColumns: {}, filters: {} },
        canCreate: true,
        headerActions: [],
        actionStates: {},
    });
    await render(() => part(ListActions));
    expect(screen.queryAllByRole('link', { name: 'New post' })).toHaveLength(shown);
});
