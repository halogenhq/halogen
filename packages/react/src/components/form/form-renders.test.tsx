// @vitest-environment jsdom
import type { Component, FormStore, ResourceRecord } from '@halogenhq/core';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { takeCommits } from '@/test/commits';

// Every field draws its label through `FieldHeading`, a list of items among them.
vi.mock('@/components/fields/field-label', async (original) => {
    const actual = await original<typeof import('@/components/fields/field-label')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, FieldHeading: counted(actual.FieldHeading, ({ id }) => id) };
});

beforeEach(() => void takeCommits());
afterEach(cleanup);

const text = (name: string, rest = {}) => ({ component: 'TextInput', name, label: name, required: false, ...rest });

const person = [
    text('name'),
    text('handle', { deriveFrom: { field: 'name', using: 'slug' } }),
    text('email', { visibleWhen: { op: 'filled', field: 'name' } }),
    text('bio'),
];

const schema = [
    {
        component: 'Section',
        heading: 'Story',
        children: [
            text('title'),
            text('slug', { deriveFrom: { field: 'title', using: 'slug' } }),
            text('subtitle', { visibleWhen: { op: 'filled', field: 'title' } }),
        ],
    },
    { component: 'Tabs', children: [{ component: 'Tab', key: 'seo', label: 'SEO', children: [text('keywords')] }] },
    { component: 'Repeater', name: 'members', label: 'members', required: false, itemLabel: 'name', children: person },
    {
        component: 'Builder',
        name: 'content',
        label: 'content',
        required: false,
        blocks: [{ name: 'heading', label: 'Heading', columns: {}, children: [text('text'), text('level')] }],
    },
    ...Array.from({ length: 30 }, (_, index) => text(`note_${index}`)),
] as unknown as Component[];

const record = {
    id: 1,
    title: 'Hello',
    slug: 'kept',
    members: [
        { name: 'Ada', handle: 'ada', email: '', bio: '' },
        { name: 'Grace', handle: 'kept', email: '', bio: '' },
    ],
    content: [
        { type: 'heading', data: { text: 'Intro', level: 'h2' } },
        { type: 'heading', data: { text: 'More', level: 'h3' } },
    ],
} as ResourceRecord;

async function renderForm() {
    const opened: { store?: FormStore } = {};
    function Form() {
        const store = useFormStore({ components: schema, operation: 'edit', record });
        opened.store = store;
        return <FormRenderer store={store} resourceUrl="/admin/posts" />;
    }
    render(<Form />);
    await act(() => vi.dynamicImportSettled());
    takeCommits();
    return opened.store!;
}

function type(id: string, value: string) {
    fireEvent.change(document.getElementById(id)!, { target: { value } });
    return takeCommits();
}

describe('a letter typed in a form', () => {
    it('draws its field alone', async () => {
        const store = await renderForm();
        expect(type('note_7', 'a')).toEqual(['note_7']);
        expect(type('note_7', 'ab')).toEqual(['note_7']);
        expect(type('title', 'Hello!')).toEqual(['title']);
        expect(type('keywords', 'rust')).toEqual(['keywords']);
        expect(store.getSnapshot().values).toMatchObject({ note_7: 'ab', title: 'Hello!', keywords: 'rust' });
    });

    it('draws the fields that derive from it and those whose conditions it changes', async () => {
        await renderForm();
        expect(type('title', '')).toEqual(['subtitle', 'title']);
        expect(type('slug', '')).toEqual(['slug']);
        cleanup();

        const fresh = await renderForm();
        act(() => fresh.setValue('members', [{ name: '', handle: '', email: '', bio: '' }]));
        takeCommits();
        expect(type('members.0.name', 'G')).toEqual(['members.0.email', 'members.0.handle', 'members.0.name']);
        expect(type('members.0.name', 'Gr')).toEqual(['members.0.handle', 'members.0.name']);
    });

    it("draws its field of a repeater's item alone, under the item's new heading", async () => {
        const store = await renderForm();
        expect(type('members.1.bio', 'C')).toEqual(['members.1.bio']);
        expect(type('members.1.name', 'Grace Hopper')).toEqual(['members.1.name']);
        expect(screen.getByRole('group', { name: 'Grace Hopper' })).toBeTruthy();
        expect(store.getSnapshot().values.members).toMatchObject([{ name: 'Ada' }, { name: 'Grace Hopper', bio: 'C' }]);
    });

    it("draws its field of a builder's block alone", async () => {
        const store = await renderForm();
        expect(type('content.0.data.text', 'Introduction')).toEqual(['content.0.data.text']);
        expect(store.getSnapshot().values.content).toMatchObject([
            { type: 'heading', data: { text: 'Introduction', level: 'h2' } },
            { type: 'heading', data: { text: 'More', level: 'h3' } },
        ]);
    });
});

describe('an error that the server answers', () => {
    it('draws its field alone, in an item or not', async () => {
        const store = await renderForm();
        act(() => store.setErrors({ note_3: 'Too short.' }));
        expect(takeCommits()).toEqual(['note_3']);
        act(() => store.setErrors({ note_3: 'Too short.', 'members.0.bio': 'Required.' }));
        expect(takeCommits()).toEqual(['members.0.bio']);
    });
});

describe('useFormSelector', () => {
    it('draws its component again for what it selects alone, and for a list once one of its items changes', () => {
        const renders = { dirty: 0, pair: 0 };
        const opened: { store?: FormStore } = {};
        function Dirty({ store }: { store: FormStore }) {
            renders.dirty++;
            return <output>{String(useFormSelector(store, (form) => form.isDirty))}</output>;
        }
        function Pair({ store }: { store: FormStore }) {
            renders.pair++;
            return <p>{useFormSelector(store, ({ values }) => [values.title, values.slug]).join(' ')}</p>;
        }
        function Page() {
            const store = useFormStore({ components: schema, operation: 'edit', record });
            opened.store = store;
            return (
                <>
                    <Dirty store={store} />
                    <Pair store={store} />
                </>
            );
        }
        render(<Page />);
        const before = { ...renders };
        act(() => opened.store!.setValue('note_1', 'a'));
        act(() => opened.store!.setValue('note_1', 'ab'));
        expect(screen.getByRole('status').textContent).toBe('true');
        expect(renders).toEqual({ dirty: before.dirty + 1, pair: before.pair });
        act(() => opened.store!.setValue('slug', 'hi'));
        expect(screen.getByText('Hello hi')).toBeTruthy();
        expect(renders).toEqual({ dirty: before.dirty + 1, pair: before.pair + 1 });
    });
});
