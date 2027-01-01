/** @module @internal */

// `@halogenhq/core/discussions`: what a page's discussion asks the server for, how its messages group into threads one
// reply deep, the mentions that its composer holds, and the message that each user saw last, which the unread count
// starts after. Only the discussion's button and sheet import it, so it is an entry of its own, which the panel's
// shell leaves out.
import type {
    DiscussionAnswer,
    DiscussionAnswerRead,
    DiscussionAssistant,
    DiscussionMessage,
    DiscussionMessageWrite,
    DiscussionPosted,
    DiscussionThread,
    DiscussionUser,
} from './contract.gen';
import type { Translator } from './i18n';
import { readJson, type StorageOwner, userStorageKey, writeJson } from './user-storage';
import { requestJson } from './writes';

// The page that ends with the newest message, or with the one before `before`. `seen` asks how many came after it.
export async function fetchThread(
    url: string,
    options: { before?: string | null; seen?: string | null } = {},
    signal?: AbortSignal,
): Promise<DiscussionThread> {
    const params: Record<string, string> = {};
    if (options.before) params.before = options.before;
    if (options.seen) params.seen = options.seen;
    return requestJson<DiscussionThread>({ method: 'get', url, params, signal });
}

// From the newest message back to `oldest`, the oldest that the sheet shows, so that an edit or a delete of a message
// that an older page brought shows too. `before` is the cursor of the messages older than those.
export async function fetchLoaded(url: string, oldest: string | null, signal?: AbortSignal): Promise<DiscussionThread> {
    const newest = await fetchThread(url, {}, signal);
    let page = newest;
    let messages = newest.messages;
    while (oldest && page.before && page.before > oldest) {
        page = await fetchThread(url, { before: page.before }, signal);
        messages = [...page.messages, ...messages];
    }
    return { ...newest, messages, before: page.before };
}

export function postMessage(url: string, input: DiscussionMessageWrite): Promise<DiscussionPosted> {
    return requestJson<DiscussionPosted>({ method: 'post', url, data: input });
}

export function editMessage(
    url: string,
    id: string,
    input: Omit<DiscussionMessageWrite, 'parentId'>,
): Promise<DiscussionPosted> {
    return requestJson<DiscussionPosted>({ method: 'patch', url: messageUrl(url, id), data: input });
}

// The message keeps its place among its replies.
export async function deleteMessage(url: string, id: string): Promise<void> {
    await requestJson<undefined>({ method: 'delete', url: messageUrl(url, id) });
}

// The assistant answers the same question again, as another message.
export function askAgain(url: string, id: string): Promise<DiscussionPosted> {
    return requestJson<DiscussionPosted>({ method: 'post', url: `${messageUrl(url, id)}/answer` });
}

// A muted thread tells the reader of a mention alone. `id` is the message that starts it.
export async function muteThread(url: string, id: string, isMuted: boolean): Promise<void> {
    await requestJson<undefined>({ method: isMuted ? 'post' : 'delete', url: `${messageUrl(url, id)}/mute` });
}

// `search` is what the user typed after `@`. Only the users who may read the discussion match.
export async function searchMentionUsers(url: string, search: string, signal?: AbortSignal): Promise<DiscussionUser[]> {
    const params: Record<string, string> = search ? { search } : {};
    return (
        (await requestJson<DiscussionUser[] | undefined>({
            method: 'get',
            url: `${url}/mentions`,
            params,
            signal,
        })) ?? []
    );
}

function messageUrl(url: string, id: string): string {
    return `${url}/${encodeURIComponent(id)}`;
}

// The replies are oldest first.
interface DiscussionThreadItem {
    message: DiscussionMessage;
    replies: DiscussionMessage[];
}

// One reply deep. A reply whose message isn't loaded yet is a thread of its own, until an older page brings that
// message.
export function threads(messages: readonly DiscussionMessage[]): DiscussionThreadItem[] {
    const items: DiscussionThreadItem[] = [];
    const byId = new Map<string, DiscussionThreadItem>();
    for (const message of messages) {
        if (!message.parentId) {
            const item = { message, replies: [] };
            byId.set(message.id, item);
            items.push(item);
        }
    }
    for (const message of messages) {
        if (!message.parentId) continue;
        const parent = byId.get(message.parentId);
        if (parent) parent.replies.push(message);
        else items.push({ message, replies: [] });
    }
    return items.sort((a, b) => compareIds(a.message.id, b.message.id));
}

// Whether the reader muted the thread, or nothing where its replies don't notify them: they wrote none of the messages
// that show, or the panel keeps no mutes.
export function muteOf({ message, replies }: DiscussionThreadItem): boolean | undefined {
    return message.isMuted || [message, ...replies].some(({ isOwn }) => isOwn) ? message.isMuted : undefined;
}

// Oldest first, an incoming message replacing the one with its ID, as an edit or a delete changes it.
export function mergeMessages(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
): DiscussionMessage[] {
    const byId = new Map(current.map((message) => [message.id, message]));
    for (const message of incoming) byId.set(message.id, message);
    return [...byId.values()].sort((a, b) => compareIds(a.id, b.id));
}

// An answer that runs or failed is the asker's to stop or to remove, and leaves nothing.
export function isUnfinished({ answer }: DiscussionMessage): boolean {
    return answer !== undefined && answer.status !== 'completed';
}

// The messages of a reload, which reads back to the oldest one shown, without an answer that was stopped since.
export function reloadMessages(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
): DiscussionMessage[] {
    const ids = new Set(incoming.map((message) => message.id));
    return mergeMessages(
        current.filter((message) => !isUnfinished(message) || ids.has(message.id)),
        incoming,
    );
}

// What a reload has to say of the assistant, by the newest answer that changed.
export function answerNews(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
): DiscussionAnswer['status'] | undefined {
    const before = new Map(current.map((message) => [message.id, message.answer?.status]));
    return incoming.filter(({ id, answer, deleted }) => answer && !deleted && before.get(id) !== answer.status).at(-1)
        ?.answer?.status;
}

// The answer that a reload brings into view: one that the user just asked for here, or one that takes the place of a
// line that they had in view.
export function answerToShow(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
    hasAsked: boolean,
    isShown: (id: string) => boolean,
): string | undefined {
    const before = new Map(current.map((message) => [message.id, message.answer?.status]));
    return incoming
        .filter(({ id, answer, isOwn }) => {
            if (!answer) return false;
            if (!before.has(id)) return hasAsked && isOwn;
            return before.get(id) === 'running' && answer.status !== 'running' && isShown(id);
        })
        .at(-1)?.id;
}

function messageIn(list: ParentNode | null | undefined, id: string): Element | null | undefined {
    return list?.querySelector(`[data-message="${id}"]`);
}

export function isInView(list: Element | null | undefined, id: string): boolean {
    const message = messageIn(list, id)?.getBoundingClientRect();
    const view = list?.getBoundingClientRect();
    return message !== undefined && view !== undefined && message.bottom > view.top && message.top < view.bottom;
}

// A message that shows whole stays where it is. The list's CSS says whether it moves smoothly.
export function bringIntoView(list: Element | null | undefined, id: string): void {
    messageIn(list, id)?.scrollIntoView({ block: 'nearest' });
}

// As the editor or the question that an action of the message opened goes, the focus returns to the `action`, or to the
// message itself once that has gone. Messages' IDs are ULIDs, so no other element of the page has one.
export function focusMessage(id: string, action?: 'reply' | 'edit' | 'delete'): void {
    const message = messageIn(document, id);
    const place = (action && message?.querySelector(`[data-message-action="${action}"]`)) ?? message;
    if (place instanceof HTMLElement) place.focus();
}

// The newest message that the user has seen whole. An answer that still runs counts as unread once it comes.
export function newestSeen(messages: readonly DiscussionMessage[]): string | undefined {
    const running = messages.findIndex(({ answer }) => answer?.status === 'running');
    return messages.filter((message, at) => (running < 0 || at < running) && !isUnfinished(message)).at(-1)?.id;
}

// Messages' IDs are ULIDs, whose text sorts by the time that they were posted.
function compareIds(a: string, b: string): number {
    return a < b ? -1 : a > b ? 1 : 0;
}

export function lastSeenKey(owner: StorageOwner, url: string): string {
    return userStorageKey('discussion-seen', owner, url);
}

export function readLastSeen(key: string): string | null {
    return readJson(key, 'text');
}

// Keeps a newer message that the user saw already.
export function writeLastSeen(key: string, id: string | null | undefined): void {
    const seen = readLastSeen(key);
    if (id && (!seen || compareIds(id, seen) > 0)) writeJson(key, id, 'text');
}

// Inertia's remembered state keeps a draft per context.
export function discussionDraftKey(url: string): string {
    return `halogen:discussion:${url}`;
}

// The picked users whose `@name` is still in `text`.
export function mentionedKeys(text: string, picked: readonly DiscussionUser[]): Array<number | string> {
    const keys: Array<number | string> = [];
    for (const user of picked) {
        if (text.includes(`@${user.name}`) && !keys.includes(user.id)) keys.push(user.id);
    }
    return keys;
}

// Whether the text mentions the assistant, by the name that the picker writes, and not a user whose name starts so.
export function mentionsAssistant(text: string, name: string, picked: readonly DiscussionUser[]): boolean {
    return picked
        .filter((user) => user.name.startsWith(name))
        .reduce((rest, user) => rest.replaceAll(`@${user.name}`, ''), text)
        .includes(`@${name}`);
}

export function withAssistant(text: string, name: string): string {
    return `@${name} ${text}`;
}

export function withoutAssistant(text: string, name: string): string {
    return text.replaceAll(`@${name} `, '').replaceAll(`@${name}`, '');
}

// What the assistant is about to read, as the composer says it before the question posts.
export function assistantReads({ reads }: DiscussionAssistant, locale: string, t: Translator): string {
    return t('discussions.assistant.reads', { list: listOf([t('discussions.assistant.thread'), ...reads], locale) });
}

// What an answer was made of.
export function answerReads({ messages, fields }: DiscussionAnswerRead, locale: string, t: Translator): string {
    return t('discussions.assistant.read', {
        list: listOf([t('discussions.assistant.messages', { count: messages }), ...fields], locale),
    });
}

function listOf(items: string[], locale: string): string {
    return new Intl.ListFormat(locale).format(items);
}
