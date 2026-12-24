// @vitest-environment jsdom
import type { Component, FormStore, ResourceRecord } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { act, cleanup, draw } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Fragment, defineComponent, h } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { takeCommits } from '@/test/commits';

// The part that draws a control, which reads its field's snapshot.
vi.mock('@/components/form/form-field/field-control.vue', async (original) => {
    const { default: Actual } = await original<{ default: object }>();
    const { counted } = await import('@/test/commits');
    return {
        default: counted(Actual as never, ({ component, context }: any) => (context.idPrefix ?? '') + component.name),
    };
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
    const Form = defineComponent(() => {
        const store = useFormStore(() => ({ components: schema, operation: 'edit', record }));
        opened.store = store;
        return () => h(FormRenderer, { store, resourceUrl: '/admin/posts' });
    });
    draw(() => h(Form));
    await act(() => vi.dynamicImportSettled());
    takeCommits();
    return opened.store!;
}

async function type(id: string, value: string) {
    await fireEvent.update(document.getElementById(id)!, value);
    return takeCommits();
}

describe('a letter typed in a form', () => {
    it('draws its field alone', async () => {
        const store = await renderForm();
        expect(await type('note_7', 'a')).toEqual(['note_7']);
        expect(await type('note_7', 'ab')).toEqual(['note_7']);
        expect(await type('title', 'Hello!')).toEqual(['title']);
        expect(await type('keywords', 'rust')).toEqual(['keywords']);
        expect(store.getSnapshot().values).toMatchObject({ note_7: 'ab', title: 'Hello!', keywords: 'rust' });
    });

    it('draws the fields that derive from it and those whose conditions it changes', async () => {
        await renderForm();
        expect(await type('title', '')).toEqual(['subtitle', 'title']);
        expect(await type('slug', '')).toEqual(['slug']);
        cleanup();

        const fresh = await renderForm();
        await act(() => fresh.setValue('members', [{ name: '', handle: '', email: '', bio: '' }]));
        takeCommits();
        expect(await type('members.0.name', 'G')).toEqual(['members.0.email', 'members.0.handle', 'members.0.name']);
        expect(await type('members.0.name', 'Gr')).toEqual(['members.0.handle', 'members.0.name']);
    });

    it("draws its field of a repeater's item alone, under the item's new heading", async () => {
        const store = await renderForm();
        expect(await type('members.1.bio', 'C')).toEqual(['members.1.bio']);
        expect(await type('members.1.name', 'Grace Hopper')).toEqual(['members.1.name']);
        expect(screen.getByRole('group', { name: 'Grace Hopper' })).toBeTruthy();
        expect(store.getSnapshot().values.members).toMatchObject([{ name: 'Ada' }, { name: 'Grace Hopper', bio: 'C' }]);
    });

    it("draws its field of a builder's block alone", async () => {
        const store = await renderForm();
        expect(await type('content.0.data.text', 'Introduction')).toEqual(['content.0.data.text']);
        expect(store.getSnapshot().values.content).toMatchObject([
            { type: 'heading', data: { text: 'Introduction', level: 'h2' } },
            { type: 'heading', data: { text: 'More', level: 'h3' } },
        ]);
    });
});

describe('an error that the server answers', () => {
    it('draws its field alone, in an item or not', async () => {
        const store = await renderForm();
        await act(() => store.setErrors({ note_3: 'Too short.' }));
        expect(takeCommits()).toEqual(['note_3']);
        await act(() => store.setErrors({ note_3: 'Too short.', 'members.0.bio': 'Required.' }));
        expect(takeCommits()).toEqual(['members.0.bio']);
    });
});

describe('useFormSelector', () => {
    it('draws its component again for what it selects alone, and for a list once one of its items changes', async () => {
        const renders = { dirty: 0, pair: 0 };
        const opened: { store?: FormStore } = {};
        const Dirty = defineComponent(
            (props: { store: FormStore }) => {
                const dirty = useFormSelector(props.store, (form) => form.isDirty);
                return () => {
                    renders.dirty++;
                    return h('output', null, String(dirty.value));
                };
            },
            { props: ['store'] },
        );
        const Pair = defineComponent(
            (props: { store: FormStore }) => {
                const pair = useFormSelector(props.store, ({ values }) => [values.title, values.slug]);
                return () => {
                    renders.pair++;
                    return h('p', null, pair.value.join(' '));
                };
            },
            { props: ['store'] },
        );
        const Page = defineComponent(() => {
            const store = useFormStore(() => ({ components: schema, operation: 'edit', record }));
            opened.store = store;
            return () => h(Fragment, [h(Dirty, { store }), h(Pair, { store })]);
        });
        draw(() => h(Page));
        const before = { ...renders };
        await act(() => opened.store!.setValue('note_1', 'a'));
        await act(() => opened.store!.setValue('note_1', 'ab'));
        expect(screen.getByRole('status').textContent).toBe('true');
        expect(renders).toEqual({ dirty: before.dirty + 1, pair: before.pair });
        await act(() => opened.store!.setValue('slug', 'hi'));
        expect(screen.getByText('Hello hi')).toBeTruthy();
        expect(renders).toEqual({ dirty: before.dirty + 1, pair: before.pair + 1 });
    });
});
