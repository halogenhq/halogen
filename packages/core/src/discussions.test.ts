import { http } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import english from '../lang/en.json';
import vietnamese from '../lang/vi.json';
import { wordsOf } from '../test/words';
import type { DiscussionMessage } from './contract.gen';
import {
    answerNews,
    answerReads,
    answerToShow,
    assistantReads,
    discussionDraftKey,
    fetchLoaded,
    lastSeenKey,
    mentionedKeys,
    mentionsAssistant,
    mergeMessages,
    muteOf,
    newestSeen,
    readLastSeen,
    reloadMessages,
    threads,
    withAssistant,
    withoutAssistant,
    writeLastSeen,
} from './discussions';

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

    it('is for the reader to mute once they wrote in it, or muted it, in a panel that keeps mutes', () => {
        const own = { ...message('01B', '01A'), isOwn: true };
        const other = message('01C', '01A');
        expect(muteOf({ message: message('01A'), replies: [own] })).toBeUndefined();
        expect(muteOf({ message: { ...message('01A'), isMuted: false }, replies: [other] })).toBeUndefined();
        expect(muteOf({ message: { ...message('01A'), isMuted: false }, replies: [other, own] })).toBe(false);
        expect(muteOf({ message: { ...message('01A'), isMuted: true }, replies: [] })).toBe(true);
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

    // A discussion of the messages `ids`, oldest first, in pages of two.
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
        expect(discussionDraftKey('/admin/posts/1/discussion')).toBe('halogen:discussion:/admin/posts/1/discussion');
    });
});

describe('mentions', () => {
    it('sends the keys of the picked users whose mention is still in the text', () => {
        const picked = [
            { id: 2, name: 'Minh Nguyen' },
            { id: 3, name: 'Ada' },
            { id: 2, name: 'Minh Nguyen' },
        ];
        expect(mentionedKeys('Thanks @Minh Nguyen!', picked)).toEqual([2]);
    });
});

describe("the assistant's answers", () => {
    const answer = (id: string, status: 'running' | 'completed' | 'failed', props = {}): DiscussionMessage => ({
        ...message(id, '01A', ''),
        answer: { status },
        ...props,
    });

    it('drops one that was stopped since the last reload, and keeps what an older page brought', () => {
        const shown = [message('01A'), answer('01B', 'running'), answer('01C', 'completed')];
        expect(reloadMessages(shown, [message('01D')]).map(({ id }) => id)).toEqual(['01A', '01C', '01D']);
        expect(reloadMessages(shown, [answer('01B', 'completed')])[1].answer?.status).toBe('completed');
    });

    it('tells of one that starts, comes or fails, once', () => {
        const running = [message('01A'), answer('01B', 'running')];
        expect(answerNews([message('01A')], running)).toBe('running');
        expect(answerNews(running, running)).toBeUndefined();
        expect(answerNews(running, [message('01A'), answer('01B', 'completed')])).toBe('completed');
        expect(answerNews(running, [message('01A'), answer('01B', 'failed')])).toBe('failed');
        expect(answerNews(running, [message('01A'), answer('01B', 'completed', { deleted: true })])).toBeUndefined();
    });

    it('comes into view for the user who just asked, and for one who had its running line in view', () => {
        const [asked, theirs] = [[message('01A')], answer('01B', 'running')];
        const own = answer('01B', 'running', { isOwn: true });
        expect(answerToShow(asked, [...asked, own], true, () => false)).toBe('01B');
        expect(answerToShow(asked, [...asked, own], false, () => true)).toBeUndefined();
        expect(answerToShow(asked, [...asked, theirs], true, () => true)).toBeUndefined();
        const came = [...asked, answer('01B', 'completed')];
        expect(answerToShow([...asked, theirs], came, false, () => true)).toBe('01B');
        expect(answerToShow([...asked, theirs], came, false, () => false)).toBeUndefined();
        expect(answerToShow(came, came, true, () => true)).toBeUndefined();
    });

    it('leaves one that runs unread until it comes, and skips one that failed', () => {
        expect(newestSeen([message('01A'), answer('01B', 'running'), message('01C')])).toBe('01A');
        expect(newestSeen([message('01A'), answer('01B', 'completed')])).toBe('01B');
        expect(newestSeen([message('01A'), answer('01B', 'failed')])).toBe('01A');
        expect(newestSeen([message('01A'), answer('01B', 'failed'), message('01C')])).toBe('01C');
    });

    it('is asked by a mention of its name alone', () => {
        const editor = { id: 4, name: 'Assistant Editor' };
        expect(mentionsAssistant('@Assistant what is open?', 'Assistant', [])).toBe(true);
        expect(mentionsAssistant('Ask the Assistant', 'Assistant', [])).toBe(false);
        expect(mentionsAssistant('@Assistant Editor, is it ready?', 'Assistant', [editor])).toBe(false);
        expect(mentionsAssistant('@Assistant Editor asked, @Assistant?', 'Assistant', [editor])).toBe(true);
        expect(withoutAssistant(withAssistant('Is it ready?', 'Assistant'), 'Assistant')).toBe('Is it ready?');
    });

    it('says what it reads, in the language of the panel', () => {
        const [inEnglish, inVietnamese] = [wordsOf(english), wordsOf(vietnamese, 'vi')];
        expect(assistantReads({ reads: ['Title', 'Stage'] }, 'en', inEnglish)).toBe(
            'It reads this discussion, Title, and Stage.',
        );
        expect(answerReads({ fields: [], messages: 1 }, 'en', inEnglish)).toBe('Read 1 message.');
        expect(answerReads({ fields: ['Tiêu đề'], messages: 7 }, 'vi', inVietnamese)).toBe(
            'Đã đọc 7 tin nhắn và Tiêu đề.',
        );
    });
});
