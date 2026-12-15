// `@halogenhq/core/discussions`: what a page's discussion asks the server for, how its messages group into threads one
// reply deep, the mentions that its composer holds, and the message that each user saw last, which the unread count
// starts after. Only the discussion's button and sheet import it, so it is an entry of its own, which the panel's
// shell leaves out.
import type {
    DiscussionMessage,
    DiscussionMessageWrite,
    DiscussionPosted,
    DiscussionThread,
    DiscussionUser,
} from './contract.gen';
import { readJson, type StorageOwner, userStorageKey, writeJson } from './user-storage';
import { requestJson } from './writes';

// The sheet's reads and writes wait for a save in flight rather than race it for the session.
const BACKGROUND = { background: true };

// The page that ends with the newest message, or with the one before `before`. `seen` asks how many came after it.
export async function fetchThread(
    url: string,
    options: { before?: string | null; seen?: string | null } = {},
    signal?: AbortSignal,
): Promise<DiscussionThread> {
    const params: Record<string, string> = {};
    if (options.before) params.before = options.before;
    if (options.seen) params.seen = options.seen;
    return requestJson<DiscussionThread>({ method: 'get', url, params, signal }, BACKGROUND);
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
    return requestJson<DiscussionPosted>({ method: 'post', url, data: input }, BACKGROUND);
}

export function editMessage(
    url: string,
    id: string,
    input: Omit<DiscussionMessageWrite, 'parentId'>,
): Promise<DiscussionPosted> {
    return requestJson<DiscussionPosted>({ method: 'patch', url: messageUrl(url, id), data: input }, BACKGROUND);
}

// The message keeps its place among its replies.
export async function deleteMessage(url: string, id: string): Promise<void> {
    await requestJson<undefined>({ method: 'delete', url: messageUrl(url, id) }, BACKGROUND);
}

// `search` is what the user typed after `@`. Only the users who may read the discussion match.
export async function searchMentionUsers(url: string, search: string, signal?: AbortSignal): Promise<DiscussionUser[]> {
    const params: Record<string, string> = search ? { search } : {};
    return (
        (await requestJson<DiscussionUser[] | undefined>(
            { method: 'get', url: `${url}/mentions`, params, signal },
            BACKGROUND,
        )) ?? []
    );
}

function messageUrl(url: string, id: string): string {
    return `${url}/${encodeURIComponent(id)}`;
}

// The replies are oldest first.
export interface DiscussionThreadItem {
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

// Oldest first, an incoming message replacing the one with its ID, as an edit or a delete changes it.
export function mergeMessages(
    current: readonly DiscussionMessage[],
    incoming: readonly DiscussionMessage[],
): DiscussionMessage[] {
    const byId = new Map(current.map((message) => [message.id, message]));
    for (const message of incoming) byId.set(message.id, message);
    return [...byId.values()].sort((a, b) => compareIds(a.id, b.id));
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
