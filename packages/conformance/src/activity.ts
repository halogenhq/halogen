import type { ActivityChange, ActivityEntry, Resource } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it } from 'vitest';
import { click, get, settle } from './harness';
import { panelPage } from './panel-page';
import { posts } from './posts';
import type { Mount } from './scene';

const restoreUrl = '/admin/posts/1/activity/01K7XRWX0E4CMFRGZ8F5T0XFJN/restore';
const change = (props: Partial<ActivityChange>): ActivityChange => ({
    field: 'title',
    label: 'Title',
    old: null,
    new: null,
    ...props,
});

const text = (name: string, label: string) => ({ component: 'TextInput', name, label, required: false });
const agenda = {
    component: 'Repeater',
    name: 'agenda_items',
    label: 'Agenda',
    required: false,
    columns: {},
    itemLabel: 'title',
    children: [text('title', 'Title'), text('minutes', 'Minutes')],
} as unknown as ActivityChange['component'];
const items = (old: unknown, current: unknown) =>
    change({
        field: 'agenda_items',
        label: 'Agenda',
        component: agenda,
        itemKeys: { agenda_items: 'id' },
        old,
        new: current,
    });
const select = (name: string) =>
    ({ component: 'Select', name, label: name, required: false }) as unknown as ActivityChange['component'];
const labels = (...pairs: [string, string][]) => pairs.map(([value, label]) => ({ value, label }));

// What the eye reads, without the label that a value repeats for a screen reader and the spaces of a component's markup.
const seen = (element: Element) => {
    const shown = element.cloneNode(true) as Element;
    for (const hidden of shown.querySelectorAll('.sr-only')) hidden.remove();
    return shown.textContent?.replaceAll(/\s+/g, '');
};

export type ActivityOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for the activity of a record on its page: what each change shows, and how its earlier values
// are restored. The suite reads the visits that the panel asks Inertia's router for, answers the restore's preview
// through Inertia's HTTP client, and fails as `runCorpus` does, on a console error or an axe violation.
export function runActivity({ mount }: ActivityOptions): void {
    describe("a record's activity", { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { answers, requests, visits } = scene;

        // The entry's own item, whose changes the queries read.
        const show = async (changes: ActivityChange[], entry: Partial<ActivityEntry> = {}) => {
            const updated = {
                id: '01K7XRWX0E4CMFRGZ8F5T0XFJN',
                event: 'updated',
                kind: 'updated',
                label: 'Updated',
                createdAt: '2026-12-20T09:00:00Z',
                actor: { name: 'Linh Tran' },
                changes,
                ...entry,
            };
            await scene.show({}, { page: 'view', props: { hasActivity: true, activity: { data: [updated] } } });
            const [actor] = await screen.findAllByText(/^Linh Tran/, undefined, { timeout: 5000 });
            return within(actor.closest('li')!);
        };
        const crossed = (element: Element) => [Boolean(element.closest('del')), Boolean(element.closest('ins'))];

        describe('shows', () => {
            it('each field under its label, from its old value to its new one', async () => {
                const entry = await show([change({ old: 'Draft', new: 'Final' })]);
                entry.getByText('Title');
                expect(crossed(entry.getByText('Draft'))).toEqual([true, false]);
                expect(crossed(entry.getByText('Final'))).toEqual([false, true]);
                await scene.audit();
            });

            it('who acted as the actor', async () => {
                const origin = { kind: 'impersonation', impersonator: 'Minh Nguyen' } as const;
                const entry = await show([change({ old: 'Draft', new: 'Final' })], { origin });
                entry.getByText('Linh Tran, by Minh Nguyen');
            });

            it('that a secret value changed, and neither value', async () => {
                const secret = { field: 'password', label: 'Password', masked: true };
                const entry = await show([change(secret)]);
                entry.getByText('changed');
                expect(entry.queryByText('Empty')).toBeNull();
            });

            it('a long value once the user asks for it', async () => {
                const body = 'word '.repeat(40).trim();
                const entry = await show([change({ field: 'body', label: 'Body', old: body, new: `${body}!` })]);
                expect(entry.queryByText(`${body}!`)).toBeNull();
                await click(entry.getByRole('button', { name: 'Show the change' }));
                entry.getByText(`${body}!`);
            });

            it('which items changed, with their changed fields alone', async () => {
                const old = [{ id: 1 }, { id: 2, title: 'Talk', minutes: 25 }, { id: 3, title: 'Drinks', minutes: 45 }];
                const current = [
                    { id: 2, title: 'Talk', minutes: 35 },
                    { id: 1 },
                    { id: 4, title: 'Lightning talks', minutes: 15 },
                ];
                const entry = await show([items(old, current)]);
                expect(entry.getAllByRole('listitem').map(seen)).toEqual([
                    'TalkMinutes2535',
                    'AddedLightningtalksMinutes15',
                    'RemovedDrinksMinutes45',
                ]);
                expect(crossed(entry.getByText('25'))).toEqual([true, false]);
                expect(crossed(entry.getByText('35'))).toEqual([false, true]);
                entry.getByText('Changed the order');
            });

            it('ten items, and the rest once the user asks for them', async () => {
                const many = Array.from({ length: 12 }, (_, id) => ({ id, title: `Slot ${id}` }));
                const entry = await show([items([], many)]);
                entry.getByText('Added Slot 9');
                expect(entry.queryByText('Added Slot 10')).toBeNull();
                await click(entry.getByRole('button', { name: 'Show 2 more changes' }));
                entry.getByText('Added Slot 11');
            });

            it('the names of the records that a write linked, unlinked or chose', async () => {
                const entry = await show([
                    change({
                        field: 'tags',
                        label: 'Tags',
                        component: select('tags'),
                        old: ['1', '4'],
                        new: ['4', '2', '3'],
                        optionLabels: { tags: labels(['1', 'PHP'], ['2', 'Rust'], ['3', 'Go']) },
                    }),
                    change({
                        field: 'reviewer_id',
                        label: 'Reviewer',
                        component: select('reviewer_id'),
                        old: 2,
                        new: 5,
                        optionLabels: { reviewer_id: labels(['2', 'Minh Nguyen']) },
                    }),
                ]);
                expect(entry.getAllByRole('listitem').map(seen)).toEqual(['AddedRust,Go', 'RemovedPHP']);
                expect(crossed(entry.getByText('Minh Nguyen'))).toEqual([true, false]);
                expect(crossed(entry.getByText('5'))).toEqual([false, true]);
            });
        });

        describe('restores', () => {
            const changes = [
                change({ old: 'TypeScript 6 in practice', new: 'TS6!!', restorable: true }),
                change({ field: 'excerpt', label: 'Excerpt', old: 'What changed.', new: 'lol', restorable: true }),
                change({ field: 'tags', label: 'Tags', old: ['1'], new: ['2'] }),
            ];
            const back = [
                change({ old: 'TS6!!', new: 'TypeScript 6 in practice' }),
                change({ field: 'excerpt', label: 'Excerpt', old: 'lol', new: 'What changed.' }),
            ];
            const open = async (button = 'Restore') => {
                const entry = await show(changes, { restoreUrl });
                await click(entry.getByRole('button', { name: button }));
                return within(await get('alertdialog', 'Restore earlier values'));
            };

            it('one field, of those that the viewer may restore', async () => {
                answers(() => ({ changes: back, version: '"v4"' }));
                const dialog = await open('Restore Excerpt');
                expect(screen.queryByRole('button', { name: 'Restore Tags' })).toBeNull();
                expect(requests.map(({ url, params }) => [url, params])).toEqual([[restoreUrl, { field: 'excerpt' }]]);
                expect(dialog.getAllByRole('radio', { name: 'Restore earlier' })).toHaveLength(1);
            });

            it('nothing where the viewer may restore no field', async () => {
                const entry = await show(changes.map((made) => ({ ...made, restorable: false })));
                expect(entry.queryByRole('button', { name: /^Restore/ })).toBeNull();
            });

            it('the earlier values that the user keeps chosen, at the version that the preview read', async () => {
                answers(() => ({ changes: back, version: '"v4"' }));
                const dialog = await open();
                const earlier = dialog.getAllByRole('radio', { name: 'Restore earlier' });
                expect(earlier.map((radio) => radio.getAttribute('aria-checked'))).toEqual(['true', 'true']);
                await scene.audit();
                await click(dialog.getAllByRole('radio', { name: 'Keep current' })[1]);
                await click(dialog.getByRole('button', { name: 'Restore' }));
                expect(visits.map(({ method, path, data, options }) => [method, path, data, options.headers])).toEqual([
                    ['post', restoreUrl, { fields: ['title'] }, { 'If-Match': '"v4"' }],
                ]);
            });

            it('no field that the server refuses, and says why under it', async () => {
                answers(() => ({ changes: back, version: '"v4"' }));
                const dialog = await open();
                await click(dialog.getByRole('button', { name: 'Restore' }));
                await visits[0].options.onError?.({ title: "You can't change Title" });
                await settle();
                await waitFor(() => dialog.getByText("You can't change Title"));
            });
        });
    });

    describe('the activity log', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);

        it('names what shows the changes of an entry by its record, or by what happened without one', async () => {
            const columns = ['label', 'record'].map((name) => ({ ...posts.table.columns[0], name, label: name }));
            const resource = {
                ...posts,
                slug: 'activity',
                recordTitleAttribute: undefined,
                table: { ...posts.table, columns },
            } as Resource;
            const entry = { changes: [change({ old: 'Rust', new: 'Rust in production' })] };
            const data = [
                { id: '01K7XRWX0E4CMFRGZ8F5T0XFJN', label: 'Updated', record: 'Rust in production', entry },
                { id: '01K7XRWX0E4CMFRGZ8F5T0XFJP', label: 'Settings saved', record: null, entry },
            ];
            const query = { sort: [], filters: {}, searchColumns: {}, page: 1, perPage: 10 };
            const records = { data, current_page: 1, per_page: 10, from: 1, to: 2 };
            const props = { resource, records, recordUrls: {}, query, can: {} };
            await scene.show({}, { component: 'Halogen/Activity/Index', url: '/admin/activity', props });
            await click(await get('button', 'Show more of Rust in production'));
            await get('button', 'Show less of Rust in production');
            await get('button', 'Show more of Settings saved');
            await scene.audit();
        });

        it('exports the log as its page filters it, when the page has an exporter', async () => {
            const query = { sort: [], filters: { event: ['updated'] }, searchColumns: {}, page: 2, perPage: 25 };
            const records = { data: [], current_page: 2, per_page: 25, from: null, to: null };
            const show = (exporter?: object) => {
                const table = { ...posts.table, columns: posts.table.columns.slice(0, 1), exporter };
                const resource = { ...posts, slug: 'activity', table } as unknown as Resource;
                const props = { resource, records, recordUrls: {}, query, can: {} };
                const url = '/admin/activity?filter[event][]=updated&page=2';
                return scene.show({}, { component: 'Halogen/Activity/Index', url, props });
            };
            await show();
            await settle();
            expect(screen.queryByRole('button', { name: 'Export' })).toBeNull();

            const columns = ['Time', 'User'].map((label) => ({ name: label.toLowerCase(), label, selected: true }));
            await show({ columns, formats: ['csv'] });
            await click(await get('button', 'Export'));
            const dialog = within(await get('dialog', /^Export/));
            await click(dialog.getByRole('checkbox', { name: 'User' }));
            await scene.audit();
            await click(dialog.getByRole('button', { name: 'Export' }));
            const [{ path, data }] = scene.visits.filter((visit) => visit.method === 'post');
            expect([path, data]).toEqual([
                '/admin/activity/exports',
                { query: 'filter%5Bevent%5D%5B%5D=updated', columns: ['time'], format: 'csv' },
            ]);
        });
    });
}
