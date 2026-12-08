import { http } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DiscussionMessage } from '../schema.gen';
import {
    draftKey,
    fetchLoaded,
    insertMention,
    lastSeenKey,
    mentionQuery,
    mentionedKeys,
    mergeMessages,
    readLastSeen,
    threads,
    writeLastSeen,
} from './index';

function message(id: string, parentId?: string, bodyHtml = `<p>${id}</p>`): DiscussionMessage {
    return { id, parentId, bodyHtml, createdAt: '2026-12-08T10:00:00Z' };
}

describe("a discussion's threads", () => {
    it('puts each reply under the message it replies to, oldest first', () => {
        const grouped = threads([message('01A'), message('01B', '01A'), message('01C'), message('01D', '01A')]);
        expect(grouped.map((item) => [item.message.id, item.replies.map((reply) => reply.id)])).toEqual([
            ['01A', ['01B', '01D']],
            ['01C', []],
        ]);
    });

    it('shows a reply whose message an older page holds as a thread of its own until that page loads', () => {
        expect(threads([message('01B', '01A'), message('01C')]).map((item) => item.message.id)).toEqual(['01B', '01C']);
    });

    it('merges a page of messages into those shown, an edited or deleted one replacing its old self', () => {
        const merged = mergeMessages(
            [message('01A'), message('01C')],
            [message('01B'), { ...message('01C'), deleted: true, bodyHtml: '' }],
        );
        expect(merged.map((each) => each.id)).toEqual(['01A', '01B', '01C']);
        expect(merged[2].deleted).toBe(true);
    });
});

describe('reloading a discussion', () => {
    afterEach(() => vi.restoreAllMocks());

    /** A discussion of the messages `ids`, oldest first, which answers pages of two. */
    function serve(ids: string[]) {
        const asked: Array<string | undefined> = [];
        vi.spyOn(http, 'getClient').mockReturnValue({
            request: async ({ params }: { params?: { before?: string } }) => {
                asked.push(params?.before);
                const end = params?.before ? ids.indexOf(params.before) : ids.length;
                const page = ids.slice(Math.max(0, end - 2), end);
                const before = end > 2 ? page[0] : undefined;
                return { data: JSON.stringify({ messages: page.map((id) => message(id)), before, canPost: true }) };
            },
        } as never);
        return asked;
    }

    it('reads every page back to the oldest message shown', async () => {
        const asked = serve(['01A', '01B', '01C', '01D', '01E']);
        const thread = await fetchLoaded('/admin/posts/1/discussion', '01B');
        expect(asked).toEqual([undefined, '01D']);
        expect(thread.messages.map((each) => each.id)).toEqual(['01B', '01C', '01D', '01E']);
        expect(thread.before).toBe('01B');
    });

    it('reads the newest page alone before any message is shown', async () => {
        const asked = serve(['01A', '01B', '01C']);
        const thread = await fetchLoaded('/admin/posts/1/discussion', null);
        expect(asked).toEqual([undefined]);
        expect(thread.messages.map((each) => each.id)).toEqual(['01B', '01C']);
        expect(thread.before).toBe('01B');
    });
});

describe('the message that the user saw last', () => {
    let stored: Map<string, string>;
    beforeEach(() => {
        stored = new Map();
        vi.stubGlobal('localStorage', {
            getItem: (key: string) => stored.get(key) ?? null,
            setItem: (key: string, value: string) => void stored.set(key, value),
        });
    });
    afterEach(() => vi.unstubAllGlobals());

    it('only moves forward, per user and per discussion', () => {
        const key = lastSeenKey({ auth: { user: { id: 7 } } }, '/admin/posts/1/discussion');
        expect(key).toBe('halogen:discussion-seen:7:/admin/posts/1/discussion');
        writeLastSeen(key, '01B');
        writeLastSeen(key, '01A');
        expect(readLastSeen(key)).toBe('01B');
        writeLastSeen(key, '01C');
        expect(readLastSeen(key)).toBe('01C');
        expect(readLastSeen(lastSeenKey({ auth: { user: { id: 8 } } }, '/admin/posts/1/discussion'))).toBeNull();
    });

    it("keys the draft by the discussion's URL", () => {
        expect(draftKey('/admin/posts/1/discussion')).toBe('halogen:discussion:/admin/posts/1/discussion');
    });
});

describe('mentions', () => {
    it('finds the mention typed before the caret, after a space or at the start', () => {
        expect(mentionQuery('Ask @mi', 7)).toEqual({ start: 4, search: 'mi' });
        expect(mentionQuery('@', 1)).toEqual({ start: 0, search: '' });
        expect(mentionQuery('mail@example', 12)).toBeNull();
        expect(mentionQuery('Ask @mi now', 11)).toBeNull();
    });

    it('replaces the typed mention with the picked name and moves the caret after it', () => {
        expect(insertMention('Ask @mi please', 4, 7, 'Minh Nguyen')).toEqual({
            text: 'Ask @Minh Nguyen  please',
            caret: 17,
        });
    });

    it('sends the keys of the picked users whose mention is still in the text', () => {
        const picked = [
            { id: 2, name: 'Minh Nguyen' },
            { id: 3, name: 'Ada' },
            { id: 2, name: 'Minh Nguyen' },
        ];
        expect(mentionedKeys('Thanks @Minh Nguyen!', picked)).toEqual([2]);
    });
});
