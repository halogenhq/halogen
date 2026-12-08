// `@halogenhq/core/discussions`: what a page's discussion asks the server for, how its messages group into threads one
// reply deep, the mentions that its composer holds, and the message that each user saw last, which the unread count
// starts after. Only the discussion's button and sheet import it, so it is an entry of its own, which the panel's
// shell leaves out.
import { http } from '@inertiajs/core';
import type { DiscussionMessage, DiscussionPosted, DiscussionThread, DiscussionUser } from '../schema.gen';
import { readStorage, type StorageOwner, userStorageKey, writeStorage } from '../user-storage';
import { afterWrites } from '../writes';

async function request<T>(config: {
    method: 'get' | 'post' | 'patch' | 'delete';
    url: string;
    params?: Record<string, string>;
    data?: unknown;
    signal?: AbortSignal;
}): Promise<T | undefined> {
    // A background request, which waits for a save in flight rather than race it for the session.
    await afterWrites();
    config.signal?.throwIfAborted();
    // Inertia's client, which sends the XSRF token and runs the app's request handlers.
    const response = await http.getClient().request({
        method: config.method,
        url: config.url,
        params: config.params,
        data: config.data === undefined ? undefined : JSON.stringify(config.data),
        headers: {
            Accept: 'application/json',
            ...(config.data === undefined ? {} : { 'content-type': 'application/json' }),
        },
        signal: config.signal,
    });
    return response.data ? (JSON.parse(response.data) as T) : undefined;
}

/**
 * The page of the discussion at `url` that ends with its newest message, or with the message before `before`, and how
 * many of the others' messages came after `seen`.
 */
export async function fetchThread(
    url: string,
    options: { before?: string | null; seen?: string | null } = {},
    signal?: AbortSignal,
): Promise<DiscussionThread> {
    const params: Record<string, string> = {};
    if (options.before) params.before = options.before;
    if (options.seen) params.seen = options.seen;
    return (await request<DiscussionThread>({ method: 'get', url, params, signal }))!;
}

/**
 * The discussion at `url` from its newest message back to `oldest`, the oldest message that the sheet shows, page by
 * page, as one page: an edit or a delete of a message that an older page brought shows as well as one of the newest.
 * Its `before` is the cursor of the messages older than those.
 */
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

/** What a message or a reply sends: its Markdown, the message it replies to, and the keys of the users it mentions. */
export interface MessageInput {
    body: string;
    parentId?: string | null;
    mentions: Array<number | string>;
}

/** Posts a message in the discussion at `url`. */
export async function postMessage(url: string, input: MessageInput): Promise<DiscussionPosted> {
    return (await request<DiscussionPosted>({ method: 'post', url, data: input }))!;
}

/** Edits the message `id` of the discussion at `url`. */
export async function editMessage(
    url: string,
    id: string,
    input: Omit<MessageInput, 'parentId'>,
): Promise<DiscussionPosted> {
    return (await request<DiscussionPosted>({ method: 'patch', url: messageUrl(url, id), data: input }))!;
}

/** Deletes the message `id` of the discussion at `url`, which keeps its place among its replies. */
export async function deleteMessage(url: string, id: string): Promise<void> {
    await request({ method: 'delete', url: messageUrl(url, id) });
}

/** The users who may read the discussion at `url` and whose name matches what the user typed after `@`. */
export async function searchMentionUsers(url: string, search: string, signal?: AbortSignal): Promise<DiscussionUser[]> {
    const params: Record<string, string> = search ? { search } : {};
    return (await request<DiscussionUser[]>({ method: 'get', url: `${url}/mentions`, params, signal })) ?? [];
}

function messageUrl(url: string, id: string): string {
    return `${url}/${encodeURIComponent(id)}`;
}

/** A message that starts a thread, with its replies, oldest first. */
export interface DiscussionThreadItem {
    message: DiscussionMessage;
    replies: DiscussionMessage[];
}

/**
 * `messages`, oldest first, as threads one reply deep: each reply under the message it replies to, and a reply whose
 * message isn't loaded yet as a thread of its own, until an older page brings that message.
 */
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

/**
 * The messages of `current` and `incoming` together, oldest first, each once, an incoming message replacing the one
 * with its ID, as an edit or a delete changes it.
 */
export function mergeMessages(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
): DiscussionMessage[] {
    const byId = new Map(current.map((message) => [message.id, message]));
    for (const message of incoming) byId.set(message.id, message);
    return [...byId.values()].sort((a, b) => compareIds(a.id, b.id));
}

/** Messages' IDs are ULIDs, whose text sorts by the time that they were posted. */
function compareIds(a: string, b: string): number {
    return a < b ? -1 : a > b ? 1 : 0;
}

/** The key under which the browser keeps the newest message of the discussion at `url` that the user of `owner` saw. */
export function lastSeenKey(owner: StorageOwner, url: string): string {
    return userStorageKey('discussion-seen', owner, url);
}

/** The newest message that the user saw, under `key`. */
export function readLastSeen(key: string): string | null {
    return readStorage(key);
}

/** Notes that the user saw `id`, unless they saw a newer message already. */
export function writeLastSeen(key: string, id: string | null | undefined): void {
    const seen = readLastSeen(key);
    if (id && (!seen || compareIds(id, seen) > 0)) writeStorage(key, id);
}

/** The key of the draft of the discussion at `url`, which Inertia's remembered state keeps per context. */
export function draftKey(url: string): string {
    return `halogen:discussion:${url}`;
}

/** The mention that the user is typing before `caret`: where its `@` stands, and what follows it. */
export function mentionQuery(text: string, caret: number): { start: number; search: string } | null {
    const before = text.slice(0, caret);
    const match = /(^|\s)@([^\s@]{0,50})$/u.exec(before);
    if (!match) return null;
    return { start: caret - match[2].length - 1, search: match[2] };
}

/** `text` with the mention typed from `start` to `caret` replaced by `@name`, and where the caret goes after it. */
export function insertMention(
    text: string,
    start: number,
    caret: number,
    name: string,
): { text: string; caret: number } {
    const mention = `@${name} `;
    return { text: text.slice(0, start) + mention + text.slice(caret), caret: start + mention.length };
}

/** The keys of the users among `picked` whose `@name` is still in `text`, each once. */
export function mentionedKeys(text: string, picked: readonly DiscussionUser[]): Array<number | string> {
    const keys: Array<number | string> = [];
    for (const user of picked) {
        if (text.includes(`@${user.name}`) && !keys.includes(user.id)) keys.push(user.id);
    }
    return keys;
}
