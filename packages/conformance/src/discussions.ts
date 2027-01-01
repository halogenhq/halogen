import type { DiscussionAssistant, DiscussionMessage, DiscussionMessageWrite, DiscussionUser } from '@halogenhq/core';
import { HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { announced, click, described, find, focus, get, press, said, settle, type } from './harness';
import { member, panelPage } from './panel-page';
import type { Mount } from './scene';

const url = '/admin/posts/1/discussion';
const minh: DiscussionUser = { id: 2, name: 'Minh Nguyen' };
const mia: DiscussionUser = { id: 3, name: 'Mia Lund' };

// Messages' IDs are ULIDs, whose text sorts by the time that they were posted.
const id = (at: number) => `01K7XRWX0E4CMFRGZ8F5T0XF${String(at).padStart(2, '0')}`;
const message = (at: number, text: string, over: Partial<DiscussionMessage> = {}): DiscussionMessage => ({
    id: id(at),
    author: minh,
    bodyHtml: text && `<p>${text}</p>`,
    createdAt: '2026-12-08T10:00:00Z',
    ...over,
});
const mine = { author: member, isOwn: true };
const answer = (at: number, status: 'running' | 'completed' | 'failed', over: Partial<DiscussionMessage> = {}) =>
    message(at, '', {
        answer: { status, ...(status === 'completed' && { read: { fields: ['Title', 'Excerpt'], messages: 7 } }) },
        ...over,
    });

const refuse = (status: number, message: string): never => {
    throw new HttpResponseError('Refused', { status, headers: {}, data: JSON.stringify({ message }) });
};

export type DiscussionsOptions = {
    // Renders each case's scene. The binding's mention menu takes what a scenario types as the user's, since an event
    // that a test sends isn't trusted.
    mount: Mount;
};

// Registers a Vitest test for a record's discussion beside its page: its messages, the composer with its mentions, and
// the assistant's answers in it. The suite answers the discussion's requests as the contract has them, and fails as
// `runCorpus` does, on a console error or an axe violation.
export function runDiscussions({ mount }: DiscussionsOptions): void {
    describe('a discussion', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { requests, answers } = scene;

        // What the server holds, the newest `perPage` first to go out.
        let messages: DiscussionMessage[];
        let perPage: number;
        let assistant: DiscussionAssistant | undefined;
        let onPost: (written: DiscussionMessageWrite) => Partial<DiscussionMessage> | void;
        let unnotified: number[];
        const serve = ({ method, url: at, params, data }: HttpRequestConfig) => {
            const asked = (params ?? {}) as { before?: string; search?: string };
            if (at === `${url}/mentions`) {
                return [minh, mia].filter(({ name }) =>
                    name.toLowerCase().includes((asked.search ?? '').toLowerCase()),
                );
            }
            if (at === url && method === 'post') {
                const written = data as unknown as DiscussionMessageWrite;
                const posted = message(messages.length + 50, written.body, {
                    ...mine,
                    parentId: written.parentId ?? undefined,
                    ...onPost(written),
                });
                messages = [...messages, posted].sort((a, b) => (a.id < b.id ? -1 : 1));
                return { message: posted, unnotified };
            }
            if (at === url) {
                const older = messages.filter((each) => !asked.before || each.id < asked.before);
                const shown = older.slice(-perPage);
                return {
                    messages: shown,
                    unread: 3,
                    canPost: true,
                    assistant,
                    ...(older.length > perPage && { before: shown[0].id }),
                };
            }
            if (at.endsWith('/mute')) return undefined;
            const named = messages.find((each) => at.startsWith(`${url}/${each.id}`));
            if (method === 'delete') messages = messages.filter((each) => each !== named);
            return method === 'delete' ? undefined : { message: named, unnotified: [] };
        };
        beforeEach(() => {
            messages = [];
            perPage = 10;
            assistant = undefined;
            onPost = () => {};
            unnotified = [];
            answers(serve);
        });

        const show = (panel: object = {}, resource: object = {}, discussion: object = {}) =>
            scene.show(panel, {
                page: 'view',
                user: member,
                resource,
                props: { discussion: { url, canPost: true, latest: messages.at(-1)?.id ?? null, ...discussion } },
            });
        const open = async (...shown: Parameters<typeof show>) => {
            await show(...shown);
            await click(await get('button', /^Discussion/));
            const box = await get<HTMLTextAreaElement>('textbox', 'Message');
            // The first page has come.
            await waitFor(() => expect(requests.length).toBeGreaterThan(0));
            await settle();
            return box;
        };
        const box = () => get<HTMLTextAreaElement>('textbox', 'Message');
        const send = async (text: string) => {
            await type(await box(), text);
            await click(await get('button', 'Send'));
        };
        const posts = () => requests.filter(({ method }) => method === 'post').map(({ url, data }) => [url, data]);

        it('counts the unread messages on its button, until the user opens it', async () => {
            messages = [message(1, 'Cut the intro?')];
            await show();
            await click(await get('button', 'Discussion, 3 unread messages'));
            await get('button', 'Discussion');
            await find({ text: 'Cut the intro?' });
        });

        it('groups the replies under their message, and keeps the place of a deleted one', async () => {
            messages = [
                message(1, 'Cut the intro?'),
                message(2, 'Yes', { parentId: id(1) }),
                message(3, '', { deleted: true }),
            ];
            await open();
            await find({ text: 'Cut the intro?' });
            expect(said(await get('list', '1 reply'))).toContain('Yes');
            await find({ text: 'This message was deleted' });
            await scene.audit();
        });

        it('shows markup as the text it is, and drops a script or a link to one that reached the page', async () => {
            messages = [
                message(1, '&lt;script&gt;alert(1)&lt;/script&gt;'),
                message(2, '<a href="javascript:alert(1)">click</a><script>alert(2)</script>'),
            ];
            await open();
            await find({ text: '<script>alert(1)</script>' });
            const [link] = await find({ text: 'click' });
            expect(link.getAttribute('href')).toBeNull();
            expect(link.closest('[role="article"], article')!.querySelector('script')).toBeNull();
        });

        it('posts a message, keeps the focus in its box, and says whom a mention did not notify', async () => {
            unnotified = [9];
            const box = await open();
            await find({ text: 'No messages yet' });
            await send('Ship it');
            expect(posts()).toEqual([[url, { body: 'Ship it', parentId: null, mentions: [] }]]);
            await screen.findByRole('article', { name: 'You' });
            await waitFor(() => expect(document.activeElement).toBe(box));
            expect(box.value).toBe('');
            expect(announced()).toContain("9 wasn't notified, because they can't see this");
            await waitFor(() => expect(announced()).toContain('Message sent'));
        });

        it('keeps the text of a message that the server refused', async () => {
            const box = await open();
            onPost = () => refuse(500, '');
            await send('Ship it');
            await waitFor(() => expect(announced()).toContain("The message couldn't be sent. Try again."));
            expect(box.value).toBe('Ship it');
        });

        it('keeps the focus on a message as its editor, its question or its text goes', async () => {
            messages = [
                message(1, 'Cut the intro?', { ...mine, body: 'Cut the intro?', canEdit: true, canDelete: true }),
            ];
            await open();
            const shown = await get('article', 'You');
            const question = () => screen.queryByRole('group', { name: 'Delete this message? Its replies stay.' });
            const push = async (name: string) => {
                const button = within(question() ?? shown.parentElement!).getByRole('button', { name });
                await focus(button);
                await click(button);
            };
            for (const action of ['Reply', 'Edit', 'Delete']) {
                await push(action);
                if (action === 'Delete') {
                    expect(document.activeElement).toBe(within(question()!).getByRole('button', { name: 'Cancel' }));
                }
                await push('Cancel');
                await waitFor(() =>
                    expect(document.activeElement).toBe(within(shown).getByRole('button', { name: action })),
                );
            }
            expect(messages).toHaveLength(1);
            await push('Delete');
            await push('Delete');
            await waitFor(() => expect(document.activeElement).toBe(shown));
            expect(messages).toEqual([]);
            expect(said(shown)).toContain('This message was deleted');
            await waitFor(() => expect(announced()).toContain('This message was deleted'));
        });

        it('mutes the threads that the reader wrote in, and keeps the focus on the button', async () => {
            messages = [
                message(1, 'Cut the intro?', { isMuted: false }),
                message(2, 'Yes', { ...mine, parentId: id(1) }),
                message(3, 'Who takes the cover?', { isMuted: false }),
                message(4, 'Ship it', { isMuted: true }),
            ];
            await open();
            await find({ text: 'Ship it' });
            await get('button', 'Unmute thread');
            const button = await get('button', 'Mute thread');
            await focus(button);
            await click(button);
            await waitFor(() => expect(button.textContent).toContain('Unmute thread'));
            expect(requests.at(-1)).toMatchObject({ method: 'post', url: `${url}/${id(1)}/mute` });
            await waitFor(() =>
                expect(announced()).toContain("Thread muted. You're still notified when someone mentions you."),
            );
            expect(document.activeElement).toBe(button);
            await click(button);
            await waitFor(() => expect(button.textContent).not.toContain('Unmute'));
            expect(requests.at(-1)).toMatchObject({ method: 'delete', url: `${url}/${id(1)}/mute` });
            await scene.audit();
        });

        it('shows what changed as it reloads, on an older page too, and reads out who wrote', async () => {
            assistant = { reads: ['Title'] };
            perPage = 2;
            messages = [
                message(1, 'Keep the benchmarks'),
                message(2, 'Typo in the title'),
                message(3, 'Cut the intro?'),
                message(4, 'Which one?'),
            ];
            await open();
            await find({ text: 'Which one?' });
            expect(screen.queryByText('Typo in the title')).toBeNull();
            await click(await get('button', 'Load older messages'));
            await find({ text: 'Typo in the title' });
            expect(screen.queryByRole('button', { name: 'Load older messages' })).toBeNull();
            messages = [
                message(1, 'Cut the benchmarks', { editedAt: '2026-12-08T11:00:00Z' }),
                message(2, '', { deleted: true }),
                ...messages.slice(2),
                message(5, 'Done'),
            ];
            // A question reads the discussion again, as a live event does.
            await send('@Assistant ready?');
            await find({ text: 'Cut the benchmarks' });
            await find({ text: 'Done' });
            expect(screen.queryByText('Typo in the title')).toBeNull();
            expect(screen.queryByText('Keep the benchmarks')).toBeNull();
            await waitFor(() => expect(announced()).toContain('New message from Minh Nguyen'));
        });

        describe('mentions a user, whom', () => {
            const options = () => screen.queryAllByRole('option').map(said);

            it('the server finds after @, and names in the message', async () => {
                const box = await open();
                expect((await get('button', 'Send')).getAttribute('aria-disabled')).toBe('true');
                await focus(box);
                await type(box, 'Ask @mi');
                await get('option', 'Minh Nguyen');
                expect(options()).toEqual(['Minh Nguyen', 'Mia Lund']);
                const { url: at, params } = requests.at(-1)!;
                expect([at, params]).toEqual([`${url}/mentions`, { search: 'mi' }]);
                await scene.audit();
                await press(box, 'ArrowDown');
                await press(box, 'ArrowUp');
                await press(box, 'Enter');
                await waitFor(() => expect(box.value).toBe('Ask @Minh Nguyen '));
                expect(document.activeElement).toBe(box);
                await press(box, 'Enter', { ctrlKey: true });
                await waitFor(() =>
                    expect(posts()).toEqual([[url, { body: 'Ask @Minh Nguyen', parentId: null, mentions: [2] }]]),
                );
            });

            it('the list leaves on Escape, with the text and Enter to the box', async () => {
                const box = await open();
                await focus(box);
                await type(box, '@mi');
                await get('option', 'Minh Nguyen');
                await press(box, 'Escape');
                await waitFor(() => expect(options()).toEqual([]));
                await get('region', 'Discussion');
                await type(box, '@mia');
                expect(options()).toEqual([]);
                expect(await press(box, 'Enter')).toBe(true);
                expect(posts()).toEqual([]);
            });

            it('says when nobody who can see it matches', async () => {
                const box = await open();
                await focus(box);
                await type(box, '@zz');
                await find({ text: 'No match among people who can see this' });
            });
        });

        describe('asks the assistant, which', () => {
            const reads = { reads: ['Title', 'Excerpt'] };
            beforeEach(() => {
                assistant = reads;
            });
            const ask = () => get('button', 'Ask the assistant');

            it('comes first after @, and says what it reads and who sees the answer before the question posts', async () => {
                const box = await open();
                await focus(box);
                await type(box, '@');
                await get('option', 'Assistant');
                await get('option', 'Mia Lund');
                expect(screen.getAllByRole('option').map(said)).toEqual(['Assistant', 'Minh Nguyen', 'Mia Lund']);
                await press(box, 'Enter');
                await waitFor(() => expect(box.value).toBe('@Assistant '));
                expect(described(box)).toMatch(
                    /^It reads this discussion, Title, and Excerpt\. ?Everyone who can open this post sees the answer\.$/,
                );
                await scene.audit();
                await type(box, '@Assistant is it ready?');
                await press(box, 'Enter', { ctrlKey: true });
                const body = { body: '@Assistant is it ready?', parentId: null, mentions: [], asksAssistant: true };
                await waitFor(() => expect(posts()).toEqual([[url, body]]));
            });

            it('takes a question from its button, gives it back, and answers it in private beside the page', async () => {
                const conversationsUrl = '/admin/assistant/conversations';
                const box = await open({ assistant: { conversationsUrl } }, { openToAi: true });
                await type(box, 'Is it ready?');
                expect(screen.queryByRole('button', { name: 'Ask privately' })).toBeNull();
                await click(await ask());
                expect(box.value).toBe('@Assistant Is it ready?');
                expect((await ask()).getAttribute('aria-pressed')).toBe('true');
                expect(document.activeElement).toBe(box);
                await click(await ask());
                expect(box.value).toBe('Is it ready?');
                expect(screen.queryByText(/It reads/)).toBeNull();
                await click(await ask());
                await click(await get('button', 'Ask privately'));
                await get('region', 'Assistant');
                await waitFor(async () =>
                    expect((await get<HTMLTextAreaElement>('textbox', 'Message')).value).toBe('Is it ready?'),
                );
                expect((await get('button', 'Rust in production')).getAttribute('aria-pressed')).toBe('true');
                expect(posts()).toEqual([]);
            });

            it('holds a question while it answers another, and lets a plain message go', async () => {
                assistant = { ...reads, isAnswering: true };
                const box = await open();
                await type(box, 'And the cover?');
                await click(await ask());
                await find({ text: "The assistant is still answering here. Ask when it's done." });
                await press(box, 'Enter', { ctrlKey: true });
                expect(posts()).toEqual([]);
                await click(await ask());
                await press(box, 'Enter', { ctrlKey: true });
                await waitFor(() =>
                    expect(posts()).toEqual([[url, { body: 'And the cover?', parentId: null, mentions: [] }]]),
                );
            });

            it('is not there for a reader who may not ask', async () => {
                assistant = undefined;
                const box = await open();
                expect(screen.queryByRole('button', { name: 'Ask the assistant' })).toBeNull();
                await focus(box);
                await type(box, '@Assis');
                await find({ text: 'No match among people who can see this' });
                await press(box, 'Escape');
                await type(box, '@Assistant?');
                await press(box, 'Enter', { ctrlKey: true });
                await waitFor(() =>
                    expect(posts()).toEqual([[url, { body: '@Assistant?', parentId: null, mentions: [] }]]),
                );
            });

            it('names who asked and what it read, and draws no image and no link out of the panel', async () => {
                const body =
                    'Cut the **intro**, @Minh Nguyen. ![pixel](https://evil.test/p.png) [out](https://evil.test) [in](/admin/posts/2)';
                messages = [answer(1, 'completed', { body, canDelete: true })];
                await open();
                const shown = await get('article', 'Assistant, asked by Minh Nguyen');
                const link = await within(shown).findByRole<HTMLAnchorElement>('link', { name: 'in' });
                expect(link.pathname).toBe('/admin/posts/2');
                expect(within(shown).getAllByRole('link')).toHaveLength(1);
                expect(within(shown).getByText('intro').tagName).toBe('STRONG');
                expect(shown.querySelector('img')).toBeNull();
                expect(said(shown)).toContain('@Minh Nguyen');
                await find({ text: 'Read 7 messages, Title, and Excerpt.' });
                await scene.audit();
            });

            it('shows whom it answers, with Stop for the one who asked', async () => {
                messages = [answer(1, 'running')];
                await open();
                await find({ text: 'The assistant is answering Minh Nguyen' });
                expect(screen.queryByRole('button', { name: 'Stop' })).toBeNull();
                messages = [answer(1, 'running', { ...mine, canDelete: true })];
                await open();
                await find({ text: 'The assistant is answering you' });
                await scene.audit();
                await click(await get('button', 'Stop'));
                await waitFor(() => expect(messages).toEqual([]));
                await waitFor(() => expect(screen.queryByText('The assistant is answering you')).toBeNull());
            });

            it('answers under the question, in view, and reads out that it does', async () => {
                const inView: string[] = [];
                vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(function (this: Element) {
                    inView.push(said(this)!);
                });
                await open();
                let at = 60;
                const asks = async (status: 'running' | 'completed', over: object) => {
                    onPost = () => {
                        messages = [...messages, answer((at += 1), status, { ...mine, ...over })];
                    };
                    await send('@Assistant ready?');
                };
                await asks('completed', { body: 'Almost.' });
                await find({ text: 'Almost.' });
                await waitFor(() => expect(announced()).toContain('The assistant answered'));
                await waitFor(() => expect(inView.at(-1)).toContain('Almost.'));
                expect(inView[0]).toContain('@Assistant ready?');
                await asks('running', { canDelete: true });
                await find({ text: 'The assistant is answering you' });
                await waitFor(() => expect(announced()).toContain('The assistant is answering'));
                await waitFor(() => expect(inView.at(-1)).toContain('The assistant is answering you'));
            });

            it("keeps a question over a limit, under the server's words", async () => {
                const box = await open();
                onPost = () => refuse(429, "You've asked the assistant enough today.");
                await send('@Assistant ready?');
                const words =
                    "You've asked the assistant enough today. Remove @Assistant to post the message without a question.";
                await waitFor(() => expect(screen.getAllByRole('alert').map(said)).toContain(words));
                expect(box.value).toBe('@Assistant ready?');
                await scene.audit();
                await click(await ask());
                expect(box.value).toBe('ready?');
                expect(screen.queryAllByRole('alert').map(said)).not.toContain(words);
            });

            it('tries a failed answer again or removes it, with the focus back in the box', async () => {
                messages = [message(1, 'Cut the intro?'), answer(2, 'failed', { ...mine, canDelete: true })];
                const box = await open();
                const failed = "The assistant couldn't answer. Only you can see this.";
                await find({ text: failed });
                await scene.audit();
                await click(await get('button', 'Try again'));
                expect(posts()).toEqual([[`${url}/${id(2)}/answer`, undefined]]);
                await waitFor(() => expect(document.activeElement).toBe(box));
                await click(await get('button', 'Remove'));
                await waitFor(() => expect(screen.queryByText(failed)).toBeNull());
                expect(messages.map(({ id }) => id)).toEqual([id(1)]);
                expect(document.activeElement).toBe(box);
            });
        });
    });
}
