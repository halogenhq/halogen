import { router } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it, vi } from 'vitest';
import { formPage, type Field } from './form-page';
import { click, find, focus, get, labelled, press, said, settle, type } from './harness';
import type { Mount } from './scene';

const text = (name: string, label: string): Field => ({ component: 'TextInput', name, label, required: false });
const profile = { component: 'Tab', key: 'profile', label: 'Profile', children: [text('name', 'Name')] };
const recovery = {
    component: 'Tab',
    key: 'recovery',
    label: 'Recovery',
    children: [text('recovery_code', 'Recovery code'), text('hint', 'Hint')],
};
const tabs: Field = { component: 'Tabs', children: [profile, recovery] };
const postStep = { component: 'Step', key: 'post', label: 'Post', children: [text('post_id', 'Post')] };
const commentStep = { component: 'Step', key: 'comment', label: 'Comment', children: [text('body', 'Body')] };
const wizard: Field = { component: 'Wizard', children: [postStep, commentStep] };

const isSelected = (tab: HTMLElement) => tab.getAttribute('aria-selected') === 'true';

export type LayoutsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each part of a form that holds its fields apart: its tabs, its wizard's steps and its
// table of contents. The suite fails as `runCorpus` does, on a console error or an axe violation.
export function runLayouts({ mount }: LayoutsOptions): void {
    describe('a form in parts', { timeout: 20_000 }, () => {
        const form = formPage(mount);
        const tab = (name: string | RegExp) => get('tab', name);
        // The address that the page took last, without a visit.
        const address = () => (vi.mocked(router.replace).mock.lastCall?.[0] as { url: string } | undefined)?.url;
        const send = async (name: string, visit: object) => {
            document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit } }));
            await settle();
        };
        describe('has tabs, which', () => {
            it('open one at a time, name it in the address, and send the fields of them all', async () => {
                await form.show([tabs]);
                expect(isSelected(await tab('Profile'))).toBe(true);
                expect(screen.queryByRole('textbox', { name: 'Recovery code' })).toBeNull();
                await type(await get('textbox', 'Name'), 'Ada');
                await click(await tab('Recovery'));
                await type(await get('textbox', 'Recovery code'), '1234');
                expect(address()).toBe('/?tab=recovery');
                await form.audit();
                expect(await form.saved()).toMatchObject({ name: 'Ada', recovery_code: '1234' });
            });

            it('open on the one that the address names, or else on their active one', async () => {
                await form.show([tabs], { props: { page: { url: '/admin/posts/create?tab=recovery' } } });
                expect(isSelected(await tab('Recovery'))).toBe(true);
                await form.clear();
                await form.show([{ ...tabs, activeTab: 'recovery' }]);
                expect(isSelected(await tab('Recovery'))).toBe(true);
            });

            it('open at once during a visit, and write the address after a save but beside a reload', async () => {
                await form.show([tabs]);
                const reload = { method: 'get', async: true, only: ['navigationBadges'] };
                const visit = { method: 'patch' };
                await send('start', reload);
                await send('start', visit);
                try {
                    await click(await tab('Recovery'));
                    expect([isSelected(await tab('Recovery')), address()]).toEqual([true, undefined]);
                } finally {
                    await send('finish', visit);
                }
                expect(address()).toBe('/?tab=recovery');
                await send('finish', reload);
            });

            it('count the errors of their fields, and open around the first one that a save refused', async () => {
                const account = { component: 'Tab', key: 'account', label: 'Account', children: [tabs] };
                const summary = {
                    component: 'Tab',
                    key: 'summary',
                    label: 'Summary',
                    children: [text('title', 'Title')],
                };
                await form.show([{ component: 'Tabs', children: [summary, account] }]);
                await form.refused({ recovery_code: 'Too long.', hint: 'Too short.' });
                const input = await get('textbox', 'Recovery code');
                await waitFor(() => expect(document.activeElement).toBe(input));
                expect(isSelected(await tab('Account, 2 errors'))).toBe(true);
                expect(isSelected(await tab('Recovery, 2 errors'))).toBe(true);
                await tab('Profile');
                await form.audit();
            });

            it("open around the first control that fails the browser's validation, and stay there", async () => {
                await form.show([tabs]);
                await tab('Profile');
                const hint = await labelled('Hint');
                const name = await labelled('Name');
                fireEvent(name, new Event('invalid', { bubbles: false }));
                // The browser runs microtasks between its reports of one validation.
                await Promise.resolve();
                fireEvent(hint, new Event('invalid', { bubbles: false }));
                await settle();
                expect(isSelected(await tab('Profile'))).toBe(true);
                fireEvent(hint, new Event('invalid', { bubbles: false }));
                await waitFor(async () => expect(isSelected(await tab('Recovery'))).toBe(true));
            });

            it('move by the arrows along their list, which a phone always lays in a row', async () => {
                await form.show([{ ...tabs, vertical: true }]);
                expect((await get('tablist')).getAttribute('aria-orientation')).toBe('vertical');
                await focus(await tab('Profile'));
                await press(await tab('Profile'), 'ArrowDown');
                expect(document.activeElement).toBe(await tab('Recovery'));
                await press(await tab('Recovery'), 'ArrowRight');
                expect(document.activeElement).toBe(await tab('Recovery'));
                await press(await tab('Recovery'), 'ArrowUp');
                expect(document.activeElement).toBe(await tab('Profile'));
                await form.clear();
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                await form.show([{ ...tabs, vertical: true }]);
                await focus(await tab('Profile'));
                await press(await tab('Profile'), 'ArrowRight');
                expect(document.activeElement).toBe(await tab('Recovery'));
            });

            it('show a badge or the count of a relationship beside their labels', async () => {
                const beats = { component: 'Hidden', name: 'beats', default: [1, 2, 3] };
                const children = [
                    { ...profile, badge: 'New' },
                    { ...recovery, badgeCount: 'beats' },
                ];
                await form.show([{ ...tabs, children }, beats]);
                await tab('Profile New');
                await tab('Recovery 3');
            });

            it('leave out one whose every field its conditions hide', async () => {
                const hidden = { ...recovery, visibleWhen: { op: 'filled', field: 'name' } };
                await form.show([{ ...tabs, children: [profile, hidden] }]);
                await tab('Profile');
                expect(screen.queryByRole('tab', { name: 'Recovery' })).toBeNull();
                await type(await get('textbox', 'Name'), 'Ada');
                await tab('Recovery');
            });
        });

        describe('is a wizard, which', () => {
            const steps = async () => within(await get('navigation', 'Steps'));
            const next = async () => click(await get('button', 'Next'));
            // The server's answer to the next step that it validates.
            const answer = (status: number, body: object) =>
                vi.mocked(globalThis.fetch).mockImplementationOnce(async () => {
                    const headers = { 'Content-Type': 'application/json', Precognition: 'true' };
                    return new Response(JSON.stringify(body), { status, headers });
                });

            it("opens the next step once the server finds the step's fields valid, and saves on the last", async () => {
                await form.show([wizard]);
                await type(await get('textbox', 'Post'), '7');
                expect(screen.queryByRole('textbox', { name: 'Body' })).toBeNull();
                expect(screen.queryByRole('button', { name: 'Create' })).toBeNull();
                const button = await get('button', 'Next');
                await focus(button);
                await click(button);
                await type(await get('textbox', 'Body'), 'First!');
                expect(form.validations.map(({ headers }) => headers.get('Precognition-Validate-Only'))).toEqual([
                    'post_id',
                ]);
                expect(address()).toBe('/?step=comment');
                expect(said(await get('navigation', 'Steps'))).toContain('Step 2 of 2');
                await form.audit();
                expect(await form.saved()).toMatchObject({ post_id: '7', body: 'First!' });
            });

            it("takes the values that the server's check of a step sets, before it opens the next one", async () => {
                await form.show([wizard]);
                await type(await get('textbox', 'Post'), '7');
                const patch = encodeURIComponent(JSON.stringify({ state: { body: 'Re: Async traits' } }));
                vi.mocked(globalThis.fetch).mockImplementationOnce(async () => {
                    const valid = { Precognition: 'true', 'Precognition-Success': 'true' };
                    return new Response(null, { status: 204, headers: { ...valid, 'Halogen-Form-State': patch } });
                });
                await next();
                expect((await get<HTMLInputElement>('textbox', 'Body')).value).toBe('Re: Async traits');
            });

            it('moves freely between the steps of a locked record, which it neither validates nor saves', async () => {
                await form.show([wizard], {
                    record: { post_id: '7', body: 'First!' },
                    resource: { form: { columns: {}, components: [], locked: true } },
                });
                await next();
                await get('textbox', 'Body');
                expect(form.validations).toEqual([]);
                expect(screen.queryByRole('button', { name: 'Save changes' })).toBeNull();
            });

            it('gives the focus to the step that opens as its button leaves, in either direction', async () => {
                await form.show([wizard]);
                await focus(await get('button', 'Next'));
                await next();
                const comment = await get('group', 'Comment');
                await waitFor(() => expect(document.activeElement).toBe(comment));
                await focus(await get('button', 'Back'));
                await click(await get('button', 'Back'));
                const post = await get('group', 'Post');
                await waitFor(() => expect(document.activeElement).toBe(post));
                await click((await steps()).getByRole('button', { name: /Comment/ }));
                await get('textbox', 'Body');
            });

            it('stays on a step that the server refuses, with the focus on its first invalid field', async () => {
                await form.show([wizard]);
                await focus(await get('button', 'Next'));
                answer(422, { message: 'Required.', errors: { post_id: ['Pick a post.'] } });
                await next();
                await find({ text: 'Pick a post.' });
                const post = await get('textbox', 'Post');
                await waitFor(() => expect(document.activeElement).toBe(post));
                answer(409, { message: 'A sent issue is locked.' });
                await next();
                await find({ text: 'A sent issue is locked.' });
                await get('textbox', 'Post');
            });

            it('opens the first step with errors as a save fails on other steps only', async () => {
                await form.show([wizard], { props: { page: { url: '/admin/posts/create?step=comment' } } });
                await get('textbox', 'Body');
                await form.refused({ post_id: 'Required.' });
                await get('textbox', 'Post');
                expect(said(await get('navigation', 'Steps'))).toContain('1 error');
            });

            it('has its steps in one tab stop, whose arrows reach a step that it does not open yet', async () => {
                await form.show([wizard]);
                const row = await steps();
                const post = row.getByRole('button', { name: /Post/ });
                const comment = row.getByRole('button', { name: /Comment/ });
                expect(post.getAttribute('aria-current')).toBe('step');
                expect(comment.getAttribute('aria-disabled')).toBe('true');
                expect([post.tabIndex, comment.tabIndex]).toEqual([0, -1]);
                await focus(post);
                await press(post, 'ArrowRight');
                expect(document.activeElement).toBe(comment);
                await click(comment);
                expect(screen.queryByRole('textbox', { name: 'Body' })).toBeNull();
                await press(comment, 'Home');
                expect(document.activeElement).toBe(post);
                await press(post, 'ArrowLeft');
                expect(document.activeElement).toBe(post);
            });

            it('swaps the arrows of its steps right to left', async () => {
                document.documentElement.dir = 'rtl';
                try {
                    await form.show([wizard]);
                    const [post, comment] = (await steps()).getAllByRole('button');
                    await focus(post);
                    await press(post, 'ArrowLeft');
                    expect(document.activeElement).toBe(comment);
                    await press(comment, 'ArrowRight');
                    expect(document.activeElement).toBe(post);
                } finally {
                    document.documentElement.removeAttribute('dir');
                }
            });

            it('names each step by its place or that it is completed, its label, its description and its errors', async () => {
                const children = [{ ...postStep, description: 'What it answers' }, commentStep];
                await form.show([{ ...wizard, children }]);
                const row = await steps();
                expect(within(row.getByRole('list')).getAllByRole('listitem')).toHaveLength(2);
                row.getByRole('button', { name: /^1\s*Post\s*What it answers$/, current: 'step' });
                row.getByRole('button', { name: /^2\s*Comment$/, current: false });
                await type(await get('textbox', 'Post'), '7');
                await next();
                await get('textbox', 'Body');
                row.getByRole('button', { name: /^Completed\s*Post\s*What it answers$/, current: false });
                const open = row.getByRole('button', { name: /^2\s*Comment$/, current: 'step' });
                expect(open.hasAttribute('aria-disabled')).toBe(false);
                await form.refused({ post_id: 'Required.' });
                await get('textbox', 'Post');
                row.getByRole('button', { name: /^1\s*Post\s*What it answers\s*1 error$/, current: 'step' });
                await form.audit();
            });

            it('starts on its start step, names its submit button, and opens any step where it is skippable', async () => {
                await form.show([{ ...wizard, startStep: 'comment', submitLabel: 'Post it' }]);
                await get('textbox', 'Body');
                expect((await get('button', 'Post it')).getAttribute('type')).toBe('submit');
                await form.clear();
                await form.show([{ ...wizard, skippableOn: ['create'] }]);
                await click((await steps()).getByRole('button', { name: /Comment/ }));
                await get('textbox', 'Body');
            });

            it('shows every step under one another on the View page', async () => {
                await form.show([wizard], { page: 'view', record: { post_id: '1', body: 'Hi' } });
                await get('region', 'Post');
                await get('group', 'Body');
                expect(screen.queryByRole('navigation', { name: 'Steps' })).toBeNull();
            });
        });

        describe('has a table of contents, which', () => {
            it('marks the section in view as the page scrolls', async () => {
                const sections = ['Story', 'Billing\naddress'].map((heading, index) => ({
                    component: 'Section',
                    heading,
                    children: [text(`note_${index}`, `Note ${index}`)],
                }));
                const columns = { default: 1 };
                await form.show(sections, { resource: { form: { columns, components: [], tableOfContents: true } } });
                const links = within(await get('navigation', 'Contents')).getAllByRole('link');
                // Each section's top on screen, which the page's scroll moves.
                const scroll = async (...tops: number[]) => {
                    for (const [index, link] of links.entries()) {
                        const section = document.getElementById(
                            decodeURIComponent(link.getAttribute('href')!.slice(1)),
                        )!;
                        section.getBoundingClientRect = () => ({ top: tops[index] }) as DOMRect;
                    }
                    fireEvent.scroll(window);
                    await new Promise(requestAnimationFrame);
                    await settle();
                };
                const current = () =>
                    links.filter((link) => link.getAttribute('aria-current') === 'location').map(said);
                await scroll(150, 950);
                expect(current()).toEqual(['Story']);
                await scroll(-800, 0);
                expect(current()).toEqual(['Billing address']);
            });
        });
    });
}
