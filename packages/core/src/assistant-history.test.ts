// @vitest-environment jsdom
import { http, HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createConversationList } from './assistant-history';
import type { Conversation, ConversationPage } from './contract.gen';
import type { Translator } from './i18n';
import { endSession } from './session-ended';

vi.mock('./session-ended', () => ({ endSession: vi.fn() }));

const url = '/admin/assistant/conversations';
const t = ((key: string) => key) as unknown as Translator;
const titled = (id: string): Conversation => ({ id, title: `Title ${id}`, lastMessageAt: '2026-12-17T08:00:00Z' });
const page = (ids: string[], nextCursor?: string): ConversationPage => ({ data: ids.map(titled), nextCursor });

const request = vi.fn<(config: HttpRequestConfig) => Promise<unknown>>();
const answer = (body: unknown) =>
    request.mockResolvedValueOnce({ status: 200, headers: {}, data: JSON.stringify(body) });
const refuse = (status: number, message?: string) =>
    request.mockRejectedValueOnce(
        new HttpResponseError('Refused', { status, headers: {}, data: JSON.stringify({ message }) }),
    );
const asked = () => request.mock.calls.map(([{ method, params }]) => [method, params?.cursor]);

function session() {
    const onFailure = vi.fn();
    const list = createConversationList({ conversationsUrl: url, t, onFailure });
    return { list, onFailure, ids: () => list.getSnapshot().conversations.map(({ id }) => id) };
}

beforeEach(() => {
    request.mockReset().mockRejectedValue(new Error('No answer was queued.'));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
});
afterEach(() => {
    vi.mocked(endSession).mockClear();
    vi.restoreAllMocks();
});

describe('createConversationList', () => {
    it('loads page after page, each conversation once', async () => {
        const { list, ids } = session();
        answer(page(['a', 'b'], 'b'));
        const loaded = list.load();
        expect(list.getSnapshot().loading).toBe(true);
        void list.load();
        await loaded;
        expect(list.getSnapshot()).toMatchObject({ loading: false, failed: false, hasMore: true });
        answer(page(['b', 'c']));
        await list.load();
        expect(ids()).toEqual(['a', 'b', 'c']);
        expect(list.getSnapshot().hasMore).toBe(false);
        expect(asked()).toEqual([
            ['get', undefined],
            ['get', 'b'],
        ]);
    });

    it.each([
        ['an empty page', () => answer(page([]))],
        ['a 404', () => refuse(404)],
    ])('starts again where the next page answers %s, since its conversation was deleted', async (_, gone) => {
        const { list, ids } = session();
        answer(page(['a', 'b'], 'b'));
        await list.load();
        gone();
        answer(page(['a', 'c'], 'c'));
        answer(page(['d']));
        await list.load();
        expect(ids()).toEqual(['a', 'c', 'd']);
        expect(list.getSnapshot().hasMore).toBe(false);
    });

    it('keeps what it shows when a page fails, and loads that page again', async () => {
        const { list, ids } = session();
        answer(page(['a'], 'a'));
        await list.load();
        refuse(500);
        await list.load();
        expect(list.getSnapshot()).toMatchObject({ loading: false, failed: true, hasMore: true });
        expect(ids()).toEqual(['a']);
        answer(page(['b']));
        await list.load();
        expect(ids()).toEqual(['a', 'b']);
        refuse(401);
        await list.load();
        expect(endSession).toHaveBeenCalledOnce();
    });

    it('renames in place, and drops one that another tab deleted', async () => {
        const { list, onFailure, ids } = session();
        answer(page(['a', 'b']));
        await list.load();
        answer({ ...titled('a'), title: 'Review desk' });
        expect(await list.rename('a', 'Review desk')).toBe(true);
        expect(list.getSnapshot().conversations[0].title).toBe('Review desk');
        refuse(422, 'The title is too long.');
        expect(await list.rename('a', 'x')).toBe(false);
        expect(onFailure).toHaveBeenLastCalledWith('The title is too long.');
        refuse(404);
        expect(await list.rename('a', 'x')).toBe(true);
        expect(onFailure).toHaveBeenLastCalledWith('assistant.history.gone');
        expect(ids()).toEqual(['b']);
    });

    it('deletes at once, puts back what the server refuses to delete, and loads more once none is left', async () => {
        const { list, onFailure, ids } = session();
        answer(page(['a', 'b'], 'b'));
        await list.load();
        refuse(500);
        const refused = list.remove('a');
        expect(ids()).toEqual(['b']);
        expect(await refused).toBe(false);
        expect(ids()).toEqual(['a', 'b']);
        expect(onFailure).toHaveBeenCalledOnce();

        refuse(404);
        expect(await list.remove('a'), 'one that is gone already').toBe(true);
        answer({});
        answer(page([]));
        answer(page(['c']));
        expect(await list.remove('b')).toBe(true);
        await vi.waitFor(() => expect(ids()).toEqual(['c']));
        expect(onFailure).toHaveBeenCalledOnce();
    });
});
