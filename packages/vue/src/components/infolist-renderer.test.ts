// @vitest-environment jsdom
import type { Component, EntryStates, Infolist, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type SetupContext } from 'vue';
import { cleanup, render } from '@/test/draw';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { english } from '@/test/catalog';

// `<WhenVisible>` reads the page itself, so it stands in as the placeholders it shows, marked with the prop it loads.
vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({ props: { panel: { locale: 'en', catalogUrl: english } } }),
    WhenVisible: ({ data }: { data: string }, { slots }: SetupContext) =>
        h('div', { 'data-loads': data }, slots.fallback?.()),
}));

const entry = (name: string, label: string, extra = {}) => ({ component: 'TextEntry', name, label, ...extra });

const section = (heading: string, ...children: object[]) => ({ component: 'Section', heading, children });

const infolist: Infolist = {
    columns: { sm: 2 },
    components: [
        entry('title', 'Title'),
        entry('secret', 'Secret', { hiddenOn: ['view'] }),
        {
            component: 'Section',
            heading: 'Activity',
            lazy: 'activity',
            children: [entry('word_count', 'Words')],
        },
        {
            component: 'Tabs',
            children: [{ component: 'Tab', key: 'more', label: 'More', children: [entry('slug', 'Slug')] }],
        },
    ] as Component[],
};

beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('InfolistRenderer', () => {
    it('shows the entries the View page shows, with their values and links', async () => {
        await render(() =>
            h(InfolistRenderer, {
                infolist,
                record: { title: 'Hello', secret: 'hush', slug: 'hello' },
                entryUrls: { title: '/blog/hello' },
            }),
        );
        expect(screen.getByRole('link', { name: 'Hello' }).getAttribute('href')).toBe('/blog/hello');
        expect(screen.queryByText('Secret')).toBeNull();
        expect(screen.getByRole('group', { name: 'Slug' }).textContent).toContain('hello');
    });

    it("writes an empty file entry's text in the size of the others", async () => {
        const poster = { component: 'FileEntry', name: 'poster', label: 'Poster', placeholder: 'No poster' };
        await render(() =>
            h(InfolistRenderer, {
                infolist: { columns: 1, components: [poster] } as unknown as Infolist,
                record: {},
                entryUrls: {},
            }),
        );
        expect((await screen.findByText('No poster')).parentElement!.classList).toContain('text-sm');
    });

    it('shows placeholders in a lazy section until its entries load, which it asks for when it shows', async () => {
        const { container } = await render(() =>
            h(InfolistRenderer, { infolist, record: { title: 'Hello' }, entryUrls: {} }),
        );
        expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
        expect(screen.getByText('Loading Activity…')).toBeTruthy();
        expect(container.querySelector('[data-loads="lazyEntries.activity"]')).toBeTruthy();
    });

    it('shows a lazy section’s entries once they load', async () => {
        await render(() =>
            h(InfolistRenderer, {
                infolist,
                record: { title: 'Hello' },
                entryUrls: {},
                lazyEntries: { activity: { values: { word_count: 3 }, urls: { word_count: '/words' } } },
            }),
        );
        expect(screen.getByRole('link', { name: '3' }).getAttribute('href')).toBe('/words');
        expect(screen.queryByText('Loading Activity…')).toBeNull();
    });

    it('counts what a section lists beside its heading once the list has loaded', async () => {
        const comments = {
            columns: {},
            components: [
                {
                    component: 'Section',
                    heading: 'Comments',
                    lazy: 'comments',
                    children: [
                        {
                            component: 'RepeatableEntry',
                            name: 'comments',
                            label: 'Comments',
                            hiddenLabel: true,
                            columns: {},
                            children: [entry('body', 'Comment')],
                        },
                    ],
                },
            ] as Component[],
        } as Infolist;
        const item = (body: string) => ({ values: { body }, urls: {} });
        const show = (lazyEntries?: object) =>
            h(InfolistRenderer, {
                infolist: comments,
                record: {},
                entryUrls: {},
                lazyEntries: lazyEntries as Record<string, EntryStates>,
            });
        const { rerender } = await render(() => show());
        expect(screen.getByRole('heading', { name: 'Comments' })).toBeTruthy();
        await rerender(() => show({ comments: { values: { comments: [item('One'), item('Two')] }, urls: {} } }));
        expect(screen.getByRole('heading', { name: 'Comments 2' })).toBeTruthy();
    });

    it('puts what follows the infolist in its main column, beside the side column', async () => {
        const page = {
            columns: {},
            components: [
                {
                    component: 'Flex',
                    from: 'lg',
                    children: [
                        { component: 'Group', children: [section('Article', entry('title', 'Title'))] },
                        { component: 'Group', grow: false, children: [section('Publishing', entry('slug', 'Slug'))] },
                    ],
                },
            ] as Component[],
        } as Infolist;
        await render(() =>
            h(
                InfolistRenderer,
                {
                    infolist: page,
                    record: { title: 'Hello', slug: 'hello' },
                    entryUrls: {},
                    fillsPage: true,
                },
                { after: () => h('p', 'Issues') },
            ),
        );
        const order = [screen.getByText('Hello'), screen.getByText('Issues'), screen.getByText('hello')];
        for (const [index, element] of order.slice(1).entries())
            expect(order[index].compareDocumentPosition(element)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    });

    it('parts a formatted text without a label from the entries around it by a rule', async () => {
        const article = {
            columns: {},
            components: [
                {
                    component: 'Section',
                    heading: 'Article',
                    children: [entry('excerpt', 'Excerpt'), entry('body', 'Body', { html: true, hiddenLabel: true })],
                },
            ] as Component[],
        } as Infolist;
        await render(() =>
            h(InfolistRenderer, {
                infolist: article,
                record: { excerpt: 'Short', body: '<p>Long</p>' },
                entryUrls: {},
            }),
        );
        const cell = (text: string) => screen.getByText(text).closest('[class*="min-w-0"][class*="col-"]')!;
        expect(cell('Long').className).toContain('not-first:border-t');
        expect(cell('Short').className).not.toContain('border-t');
    });

    it('shows a repeatable entry’s children for each of its records', async () => {
        const comments: Infolist = {
            columns: {},
            components: [
                {
                    component: 'RepeatableEntry',
                    name: 'comments',
                    label: 'Comments',
                    columns: {},
                    placeholder: 'No comments yet',
                    children: [entry('body', 'Body')],
                },
            ] as Component[],
        };
        const record: ResourceRecord = {
            comments: [
                { values: { body: 'First!' }, urls: { body: '/comments/1' } },
                { values: { body: 'Second' }, urls: {} },
            ],
        };
        await render(() => h(InfolistRenderer, { infolist: comments, record, entryUrls: {} }));
        expect(screen.getAllByRole('group', { name: 'Body' }).map((group) => group.textContent)).toEqual([
            'BodyFirst!',
            'BodySecond',
        ]);
        expect(screen.getByRole('link', { name: 'First!' }).getAttribute('href')).toBe('/comments/1');
        cleanup();
        await render(() => h(InfolistRenderer, { infolist: comments, record: { comments: [] }, entryUrls: {} }));
        expect(screen.getByText('No comments yet')).toBeTruthy();
    });

    it('draws a repeatable entry’s records as rows inside a section’s card, never as cards in the card', async () => {
        const section: Infolist = {
            columns: {},
            components: [
                {
                    component: 'Section',
                    heading: 'Dates, words and comments',
                    children: [
                        {
                            component: 'RepeatableEntry',
                            name: 'comments',
                            label: 'Comments',
                            columns: {},
                            children: [entry('body', 'Body')],
                        },
                    ],
                },
            ] as Component[],
        };
        const record: ResourceRecord = { comments: [{ values: { body: 'First!' }, urls: {} }] };
        await render(() => h(InfolistRenderer, { infolist: section, record, entryUrls: {}, fillsPage: true }));
        const card = screen.getByRole('group', { name: 'Body' }).closest('[data-halogen-card]')!;
        expect(card.querySelector('[data-halogen-card]')).toBeNull();
    });

    it('lays a section and a tab out in their own columns, and in the infolist’s without them', async () => {
        const laid: Infolist = {
            columns: { default: 1, md: 2 },
            components: [
                {
                    component: 'Section',
                    heading: 'Publishing',
                    columns: { default: 1, md: 3 },
                    children: [entry('stage', 'Stage')],
                },
                { component: 'Section', heading: 'Text', children: [entry('title', 'Title')] },
                {
                    component: 'Tabs',
                    children: [
                        {
                            component: 'Tab',
                            key: 'more',
                            label: 'More',
                            columns: { default: 4 },
                            children: [entry('slug', 'Slug')],
                        },
                    ],
                },
            ] as Component[],
        };
        await render(() => h(InfolistRenderer, { infolist: laid, record: {}, entryUrls: {} }));
        const grid = (name: string) =>
            screen.getByRole('group', { name }).closest<HTMLElement>('[data-slot="grid"]')!.style;
        expect(grid('Stage').getPropertyValue('--grid-columns-md')).toBe('repeat(3, minmax(0, 1fr))');
        expect(grid('Title').getPropertyValue('--grid-columns-md')).toBe('repeat(2, minmax(0, 1fr))');
        expect(grid('Slug').getPropertyValue('--grid-columns')).toBe('repeat(4, minmax(0, 1fr))');
    });

    it('gives a short fact one of the infolist’s columns, and what may be long all of them', async () => {
        const facts: Infolist = {
            columns: { default: 1, md: 2 },
            components: [
                entry('stage', 'Stage'),
                entry('body', 'Body', { html: true }),
                entry('wide', 'Wide', { columnSpan: { default: 'full' } }),
                {
                    component: 'Section',
                    heading: 'Dates',
                    children: [entry('created', 'Created'), entry('tags', 'Tags', { list: true })],
                },
            ] as Component[],
        };
        await render(() => h(InfolistRenderer, { infolist: facts, record: { tags: ['a'] }, entryUrls: {} }));
        const place = (name: string) =>
            screen
                .getByRole('group', { name })
                .closest<HTMLElement>('[style*="--grid-column"]')!
                .style.getPropertyValue('--grid-column-md');
        expect(place('Stage')).toBe('span 1 / span 1');
        expect(place('Created')).toBe('span 1 / span 1');
        // What spans every column at every size sets it once, at the base.
        for (const name of ['Body', 'Wide', 'Tags']) expect(place(name)).toBe('');
    });

    it('leaves no entry loose on a page: the entries that no section holds share a card (U7)', async () => {
        const record = { title: 'Hello', slug: 'hello' };
        await render(() => h(InfolistRenderer, { infolist, record, entryUrls: {}, fillsPage: true }));
        const card = (name: string) => screen.getByRole('group', { name }).closest('[data-halogen-card]');
        expect(card('Title')).not.toBeNull();
        expect(card('Slug')).not.toBeNull();
        expect(card('Slug')).not.toBe(card('Title'));
        expect(screen.getByRole('group', { name: 'Activity' }).querySelector('[data-halogen-card]')).not.toBeNull();
        cleanup();

        // In a modal, the modal is the entries' frame.
        await render(() => h(InfolistRenderer, { infolist, record, entryUrls: {} }));
        expect(card('Title')).toBeNull();
    });
});
