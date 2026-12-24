// @vitest-environment jsdom
import type { Records, Resource, TableQuery } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { announce } from '@ui-sdk/core';
import { expect, it, onTestFinished, vi } from 'vitest';
import { nextTick } from 'vue';
import { useListSession } from '@/lib/use-list-session';
import { showPage } from '@/test/draw';
import { withArgument } from '@/test/hook';
import { page } from '@/test/page';

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce: vi.fn(),
}));

const query = { search: null, searchColumns: {}, sort: [], page: 1, perPage: 10, filters: {} } as unknown as TableQuery;
const recordsOf = (total: number) =>
    ({ data: [{ id: 1 }], total, from: 1, to: 1, current_page: 1, last_page: 1, per_page: 10 }) as unknown as Records;
const list = (records: Records) => ({
    resource: { slug: 'posts', modelLabel: 'post', table: { columns: [], filters: [] } } as unknown as Resource,
    base: '/admin/posts',
    query,
    records,
    searchCapped: false,
    hasDefaultView: false,
    queryProps: [],
});

it("announces a visit's summary, though the answer brings what the session read as it started anew", async () => {
    vi.useFakeTimers();
    onTestFinished(() => void vi.useRealTimers());
    vi.spyOn(router, 'get').mockImplementation(() => {});
    showPage('/admin/posts', { auth: { user: { id: 7 } } });
    const { result, rerender } = withArgument(
        (options: () => ReturnType<typeof list>) => useListSession(options),
        list(recordsOf(4)),
    );
    await nextTick();

    result.visit({ page: 2 });
    await rerender(list(recordsOf(3)));
    Object.assign(page.props.auth as object, { user: { id: 7 } });
    await nextTick();
    vi.advanceTimersByTime(1000);
    expect(announce).toHaveBeenCalledExactlyOnceWith('1 post');
});
