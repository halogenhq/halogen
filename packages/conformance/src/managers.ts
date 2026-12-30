import { managerProp, type Resource } from '@halogenhq/core';
import { router } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { chooseFiles, click, described, find, get, labelled, said, settle, type } from './harness';
import { panelPage } from './panel-page';
import { posts, records, row } from './posts';
import type { Mount } from './scene';

const comments = { name: 'comments', label: 'Comments', icon: 'message-square' };
const reviews = { name: 'reviews', label: 'Reviews' };
const badges = {
    comments: { label: '12' },
    reviews: { label: '3', color: 'warning', tooltip: 'Awaiting review' },
};

const title = { component: 'TextInput', name: 'title', label: 'Title', required: true };
const note = { component: 'TextInput', name: 'note', label: 'Note', required: false };
const create = { type: 'action', name: 'create', label: 'New post', isBuiltin: true };
const edit = { type: 'action', name: 'edit', label: 'Edit', isBuiltin: true };
const url = '/admin/staff/1/relations/posts';

const push = async (name: string | RegExp) => click(await get('button', name));

export type ManagersOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for what a record's page shows of the records related to it: the tabs of its relation
// managers, when each table loads, and the form in which a related record is written. The suite reads the visits that the
// panel asks Inertia's router for, and fails as `runCorpus` does, on a console error or an axe violation.
export function runManagers({ mount }: ManagersOptions): void {
    describe('a relation manager', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { answers, holds, requests, visits } = scene;

        describe('on the page of its record', () => {
            const show = (relationManagers: object[], props: object = {}) =>
                scene.show({}, { page: 'view', props: { relationManagers, relationManagerBadges: badges, ...props } });
            const loaded = () => visits.flatMap(({ options }) => options.only ?? []);

            // Holds the address that a tab writes until the test lets it land.
            function holdAddress() {
                const written: (() => void)[] = [];
                vi.mocked(router.replace).mockImplementation(
                    (visit) => void written.push(() => visit?.onFinish?.(visit as never)),
                );
                return written;
            }

            afterEach(() => vi.unstubAllGlobals());

            it('is a section under its heading where it stands alone, with its badge', async () => {
                await show([comments]);
                const section = within(await get('region', /^Comments\s*12$/));
                expect(said(section.getByRole('heading', { level: 2 }))).toMatch(/^Comments ?12$/);
                section.getByText('Loading Comments…');
                expect(screen.queryByRole('tablist')).toBeNull();
                await scene.audit();
            });

            it('is a tab beside others, whose badge says what it counts', async () => {
                await show([comments, reviews]);
                expect((await get('tab', /^Comments\s*12$/)).getAttribute('aria-selected')).toBe('true');
                await get('tab', /^Reviews\s*3\s*Awaiting review$/);
                const color = (count: string) =>
                    screen.getByText(count).closest('[data-halogen-badge]')?.getAttribute('data-halogen-color');
                expect([color('12'), color('3')]).toEqual(['gray', 'warning']);
                expect(screen.queryByRole('heading', { name: /Comments|Reviews/ })).toBeNull();
                await scene.audit();
            });

            it('stands under its heading in the tab of its group', async () => {
                await show([{ name: 'talk', label: 'Talk', managers: [comments, reviews] }]);
                await get('tab', 'Talk');
                await get('heading', /^Comments\s*12$/);
                await get('heading', /^Reviews\s*3\s*Awaiting review$/);
            });

            it("follows the record's own tab where the resource combines them", async () => {
                await show([comments], { relationManagersCombined: true });
                expect((await get('tab', 'View')).getAttribute('aria-selected')).toBe('true');
                expect((await get('tab', /^Comments\s*12$/)).getAttribute('aria-selected')).toBe('false');
            });

            it('loads as its tab opens, wherever the page is scrolled, once the address names the tab', async () => {
                const written = holdAddress();
                await show([comments, reviews]);
                await click(await get('tab', /^Reviews/));
                expect(written).toHaveLength(1);
                expect(loaded(), 'no reload starts from the address without the tab').toEqual([]);
                written[0]();
                await waitFor(() => expect(loaded()).toEqual([managerProp('reviews')]));
            });

            it('waits for the address of its tab even where its table shows at once', async () => {
                const seen: Element[] = [];
                vi.stubGlobal(
                    'IntersectionObserver',
                    class {
                        constructor(private readonly report: IntersectionObserverCallback) {}
                        observe(element: Element) {
                            seen.push(element);
                            this.report([{ isIntersecting: true } as IntersectionObserverEntry], this as never);
                        }
                        disconnect() {}
                    },
                );
                const written = holdAddress();
                await show([comments, reviews]);
                await waitFor(() => expect(loaded()).toEqual([managerProp('comments')]));
                await click(await get('tab', /^Reviews/));
                const [loading] = await find({ text: 'Loading Reviews…' });
                await waitFor(() => expect(seen.some((element) => element.contains(loading))).toBe(true));
                expect(loaded(), 'no reload starts from the address without the tab').toHaveLength(1);
                written[0]();
                await waitFor(() => expect(loaded()).toEqual([managerProp('comments'), managerProp('reviews')]));
            });
        });

        describe('writes a related record in a form, which', () => {
            const show = async (form: object, page: Record<string, unknown> = {}, rows = records) => {
                const table = { ...posts.table, headerActions: [create], recordActions: [edit], createAnother: true };
                const resource = { ...posts, form: { ...posts.form, ...form }, table } as unknown as Resource;
                await scene.clear();
                await scene.draw({ resource, records: rows, props: { page } });
            };
            const editing = async () => {
                await click(within(await row('Async traits')).getByText('draft'));
                return get('dialog', 'Edit Async traits');
            };
            // Opens the Edit of the second row, whose record the server sends as `record`.
            const open = async (form: object, sent: object = {}, page: Record<string, unknown> = {}) => {
                answers(() => ({ record: { ...records[1] }, ...sent }));
                await show(form, page);
                const dialog = await editing();
                await waitFor(() => expect(dialog.querySelector('[aria-busy=true]')).toBeNull());
                return dialog;
            };
            const closed = () => waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
            const field = (label: string | RegExp = /^Title/) => labelled(label);
            const succeed = async (at = visits.length - 1) => {
                await visits[at].options.onSuccess?.({ props: {}, flash: {} } as never, {} as never);
                await settle();
            };

            it('waits under the title of its row, then opens at the first field without a value', async () => {
                const held = holds();
                await show({ components: [title, note] });
                const dialog = within(await editing());
                const heading = dialog.getByRole('heading', { name: 'Edit Async traits' });
                await waitFor(() => expect(document.activeElement).toBe(heading));
                dialog.getByText('Title');
                expect(dialog.queryByRole('textbox')).toBeNull();
                expect(dialog.getByRole('button', { name: 'Save changes' })).toHaveProperty('disabled', true);

                await held[0].answer({ record: { ...records[1], note: null } });
                await waitFor(() => expect(document.activeElement).toBe(dialog.getByRole('textbox', { name: 'Note' })));
                expect(await field()).toHaveProperty('value', 'Async traits');
                expect(dialog.getByRole('button', { name: 'Save changes' })).toHaveProperty('disabled', false);
                await scene.audit();
            });

            it('closes where its record fails to load, and says so', async () => {
                const held = holds();
                await show({ components: [title] });
                await editing();
                await held[0].fail(500, 'Server Error');
                await closed();
                await find({ text: { message: 'relation_managers.failed' } });
            });

            it('saves the record under its owner, and closes', async () => {
                await open({ components: [title] });
                await type(await field(), 'Borrowing');
                await push('Save changes');
                const [{ method, path, data, options }] = visits;
                expect([method, path, options.only]).toEqual(['patch', `${url}/2`, [managerProp('posts')]]);
                expect(data).toMatchObject({ title: 'Borrowing' });
                await succeed();
                await closed();
            });

            it('asks before it drops a change, unless the panel turns the question off', async () => {
                await open({ components: [title] });
                await type(await field(), 'Borrowing');
                await push('Cancel');
                const question = within(await get('alertdialog', 'Discard your changes?'));
                await click(question.getByRole('button', { name: 'Keep editing' }));
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                expect(await field()).toHaveProperty('value', 'Borrowing');
                await push('Cancel');
                await get('alertdialog');
                await push('Discard changes');
                await closed();

                await open({ components: [title] }, {}, { panel: { withoutUnsavedChangesAlerts: true } });
                await type(await field(), 'Borrowing');
                await push('Cancel');
                await closed();
                expect(screen.queryByRole('alertdialog')).toBeNull();
                expect(visits).toEqual([]);
            });

            it("opens on the content locale that the page's address names", async () => {
                const available = [
                    { code: 'en', label: 'English' },
                    { code: 'vi', label: 'Vietnamese' },
                ];
                const form = {
                    components: [{ ...title, translatable: true }],
                    locales: { available, active: 'en' },
                };
                const translated = { en: 'Async traits', vi: 'Trait bất đồng bộ' };
                const record = { id: 2, $title: 'Async traits', title: translated };
                await open(form, { record }, { url: '/admin/staff/1?locale=vi' });
                expect(await field()).toHaveProperty('value', translated.vi);
                expect((await get('button', 'Vietnamese')).getAttribute('aria-pressed')).toBe('true');
            });

            it('shows a locked record under the reason, with nothing to change or save', async () => {
                const reason = { component: 'Callout', heading: 'The post is published.', status: 'warning' };
                const lockedForm = { components: [reason, { ...title, disabled: true }] };
                const dialog = within(await open({ components: [title] }, { lockedForm }));
                expect(said(dialog.getByRole('note'))).toContain('The post is published.');
                await dialog.findByRole('group', { name: 'Title' });
                expect(dialog.queryByRole('textbox')).toBeNull();
                expect(dialog.queryByRole('button', { name: 'Save changes' })).toBeNull();
                expect(dialog.getAllByRole('button', { name: 'Close' }).length).toBeGreaterThan(0);
            });

            it('uploads a file for the record, by its path under its owner', async () => {
                const cover = { component: 'FileUpload', name: 'cover', label: 'Cover', required: false };
                await open({ components: [cover] }, { record: { ...records[1], cover: null } });
                requests.length = 0;
                answers(() => ({ token: 't-1' }));
                await chooseFiles(new File(['pdf'], 'talk.pdf', { type: 'application/pdf' }));
                await waitFor(() => expect(requests).toHaveLength(1));
                const sent = new URL(requests[0].url, location.href);
                expect(sent.pathname).toBe('/admin/uploads');
                expect(Object.fromEntries(sent.searchParams)).toEqual({
                    resource: 'staff/1/relations/posts',
                    record: '2',
                    field: 'cover',
                });
            });

            it('sends the values of the save button that the user pressed, and closes', async () => {
                const published = { component: 'Toggle', name: 'published', label: 'Published', required: false };
                const saveButtons = [{ name: 'publish', label: 'Publish', values: { published: true } }];
                const record = { ...records[1], published: false };
                await open({ components: [title, published], saveButtons }, { record });
                await push('Publish');
                expect([visits[0].path, Object.fromEntries(visits[0].query)]).toEqual([
                    `${url}/2`,
                    { _button: 'publish' },
                ]);
                await succeed();
                await closed();
            });

            it('creates a record, and starts over for the next where the user asks to', async () => {
                await show({ components: [title] });
                await click((await find({ role: 'button', name: 'New post' }))[0]);
                await type(await field(), 'Borrowing');
                await push('Create and add another');
                expect([visits[0].method, visits[0].path]).toEqual(['post', url]);
                expect(visits[0].data).toMatchObject({ title: 'Borrowing' });
                await succeed();
                await waitFor(async () => expect(await field()).toHaveProperty('value', ''));

                await type(await field(), 'Lifetimes');
                // The Enter key presses the form's one submit button.
                const submits = [...(await field()).closest('form')!.querySelectorAll('[type=submit]')];
                expect(submits.map(said)).toEqual(['Create']);
                await click(submits[0]);
                expect(visits[1].data).toMatchObject({ title: 'Lifetimes' });
                await succeed();
                await closed();
            });

            it("says a field's refusal under it, and stays open", async () => {
                await open({ components: [title] });
                await type(await field(), 'Borrowing');
                await push('Save changes');
                await visits[0].options.onError?.({ title: 'The title is taken.' });
                await settle();
                await waitFor(async () => expect(described(await field())).toContain('The title is taken.'));
                await get('dialog', 'Edit Async traits');
            });

            it("has its wizard's buttons in place of its own", async () => {
                const step = (label: string, child: object) => ({
                    component: 'Step',
                    key: label,
                    label,
                    children: [child],
                });
                await show({
                    components: [{ component: 'Wizard', children: [step('Post', title), step('Text', note)] }],
                });
                await click((await find({ role: 'button', name: 'New post' }))[0]);
                const next = await get<HTMLButtonElement>('button', 'Next');
                const names = within(next.parentElement!).getAllByRole('button').map(said);
                expect(names).toEqual(['Cancel', 'Next']);
                expect([next.type, next.form]).toEqual(['submit', (await field()).form]);
                expect(screen.queryByRole('button', { name: 'Create' })).toBeNull();
            });
        });
    });
}
