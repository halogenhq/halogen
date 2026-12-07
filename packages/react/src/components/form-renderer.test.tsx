// @vitest-environment jsdom
import {
    resolveForm,
    type AnyComponent,
    type Responsive,
    type FormStore,
    type FormStoreValues,
    type ResourceRecord,
} from '@halogenhq/core';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormRenderer } from '@/components/form-renderer';
import { useFormStore } from '@/lib/form-store';

afterEach(cleanup);

const published = { op: 'isTrue', field: 'published' } as const;

const components = [
    { component: 'TextInput', name: 'title', label: 'Title', required: true, helperText: 'Shown in lists.' },
    { component: 'Toggle', name: 'published', label: 'Published', required: false },
    {
        component: 'DateTimePicker',
        name: 'published_at',
        label: 'Published at',
        required: false,
        visibleWhen: published,
        requiredWhen: published,
    },
] as AnyComponent[];

/** Renders the form over its store, and keeps the latest store in `store.current`. */
function renderForm(
    record?: ResourceRecord,
    schema: AnyComponent[] = components,
    columns?: Responsive<number>,
    draft?: FormStoreValues,
) {
    const store: { current?: FormStore } = {};
    function Form() {
        store.current = useFormStore(
            schema,
            record ? 'edit' : 'create',
            record,
            undefined,
            undefined,
            undefined,
            draft,
        );
        return <FormRenderer store={store.current} resourceUrl="/admin/posts" columns={columns} />;
    }
    render(<Form />);
    return store as { current: FormStore };
}

describe('FormRenderer', () => {
    it('shows and requires a field while its condition holds, from the store alone', async () => {
        const store = renderForm();
        const publishedAt = await screen.findByLabelText('Published at');
        expect(publishedAt.closest('[hidden]')).not.toBeNull();
        expect(publishedAt).toHaveProperty('disabled', true);

        fireEvent.click(screen.getByRole('switch'));
        expect(store.current.values.published).toBe(true);
        expect(publishedAt.closest('[hidden]')).toBeNull();
        expect(publishedAt).toHaveProperty('disabled', false);
        expect(publishedAt).toHaveProperty('required', true);

        fireEvent.click(screen.getByRole('switch'));
        expect(publishedAt.closest('[hidden]')).not.toBeNull();
    });

    it('submits nothing for a hidden field that was filled', async () => {
        const store = renderForm();
        fireEvent.click(screen.getByRole('switch'));
        fireEvent.change(await screen.findByLabelText('Published at'), { target: { value: '2026-12-02T10:30:15' } });
        fireEvent.click(screen.getByRole('switch'));
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello' } });
        const { values } = resolveForm(store.current.fields, store.current.values, 'create');
        expect(values).toEqual({ title: 'Hello', published: false });
    });

    it('is dirty once a value differs from the one it started with', () => {
        const store = renderForm({ title: 'Hello', published: false, published_at: null });
        expect(store.current.isDirty).toBe(false);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello!' } });
        expect(store.current.isDirty).toBe(true);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello' } });
        expect(store.current.isDirty).toBe(false);
    });

    it("opens clean over a rich editor whose HTML the editor reads differently from the record's (B3)", async () => {
        const description = {
            component: 'RichEditor',
            name: 'description',
            label: 'Description',
            required: false,
            nullable: true,
            toolbarButtons: [['bold', 'link'], ['bulletList']],
            fileAttachmentsAcceptedFileTypes: [],
        } as AnyComponent;
        // The editor reads a list item's text as a paragraph, `<li><p>One</p></li>`.
        const store = renderForm({ description: '<p>Hello</p><ul><li>One</li></ul>' }, [description]);
        await screen.findByRole('textbox', { name: 'Description' });
        await act(async () => {});
        expect(store.current.values.description).toBe('<p>Hello</p><ul><li>One</li></ul>');
        expect(store.current.isDirty).toBe(false);
    });

    it("starts from a restored draft, unsaved, over the record's values", () => {
        const record = { title: 'Hello', published: false, published_at: null };
        const store = renderForm(record, components, undefined, { title: 'Hello, draft' });
        expect(screen.getByLabelText('Title')).toHaveProperty('value', 'Hello, draft');
        expect(store.current.values.published).toBe(false);
        expect(store.current.isDirty).toBe(true);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello' } });
        expect(store.current.isDirty, "the record's values are the form's defaults").toBe(false);
    });

    it('describes a field by its helper text', () => {
        renderForm();
        const title = screen.getByLabelText('Title');
        expect(title.getAttribute('aria-describedby')).toBe('title-description');
        expect(document.getElementById('title-description')?.textContent).toBe('Shown in lists.');
    });

    it('links the error of a field whose conditions never settle, and disables it', () => {
        const cycle = [
            {
                component: 'TextInput',
                name: 'code',
                label: 'Code',
                required: false,
                hiddenWhen: { op: 'filled', field: 'code' },
            },
        ] as AnyComponent[];
        renderForm({ code: 'x' }, cycle);
        const code = screen.getByLabelText('Code');
        expect(code.getAttribute('aria-describedby')).toBe('code-error');
        expect(code).toHaveProperty('disabled', true);
        expect(document.getElementById('code-error')?.textContent).toBe("This field's conditions never settle.");
    });

    it('shows disabled and read-only fields, which submit nothing, and describes a field by its hint', () => {
        const schema = [
            { component: 'TextInput', name: 'code', label: 'Code', required: false, readOnly: true, hint: 'Fixed' },
            { component: 'Toggle', name: 'pinned', label: 'Pinned', required: false, readOnly: true },
            { component: 'Textarea', name: 'notes', label: 'Notes', required: false, disabledOn: ['edit'] },
            { component: 'TextInput', name: 'title', label: 'Title', required: false, hiddenLabel: true },
        ] as AnyComponent[];
        const store = renderForm({ code: 'A1', pinned: true, notes: 'n', title: 'T' }, schema);
        const code = screen.getByLabelText('Code');
        expect([code.hasAttribute('readonly'), code.hasAttribute('disabled')]).toEqual([true, false]);
        expect(code.getAttribute('aria-describedby')).toBe('code-hint');
        expect(document.getElementById('code-hint')?.textContent).toBe('Fixed');
        expect(screen.getByRole('switch').hasAttribute('data-disabled')).toBe(true);
        expect(screen.getByLabelText('Notes')).toHaveProperty('disabled', true);
        expect(screen.getByText('Title').className).toContain('sr-only');
        expect(resolveForm(store.current.fields, store.current.values, 'edit').values).toEqual({ title: 'T' });
    });

    it('focuses the field with autofocus when the page opens', () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            { component: 'TextInput', name: 'code', label: 'Code', required: false, autofocus: true },
        ] as AnyComponent[];
        renderForm(undefined, schema);
        expect(document.activeElement).toBe(screen.getByLabelText('Code'));
    });

    it('derives a slug from the title until the user edits the slug', () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            {
                component: 'TextInput',
                name: 'slug',
                label: 'Slug',
                required: false,
                deriveFrom: { field: 'title', using: 'slug' },
            },
        ] as AnyComponent[];
        const store = renderForm(undefined, schema);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello World' } });
        expect(store.current.values.slug).toBe('hello-world');
        fireEvent.change(screen.getByLabelText('Slug'), { target: { value: 'hi' } });
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello again' } });
        expect(store.current.values).toEqual({ title: 'Hello again', slug: 'hi' });

        cleanup();
        const edited = renderForm({ title: 'News', slug: 'latest' }, schema);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Old news' } });
        expect(edited.current.values.slug).toBe('latest');
        cleanup();
        const derived = renderForm({ title: 'News', slug: 'news' }, schema);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Old news' } });
        expect(derived.current.values.slug).toBe('old-news');
    });

    it("shows an entry's value from the record, which the form never submits", async () => {
        const schema = [
            ...components,
            { component: 'TextEntry', name: 'word_count', label: 'Words', hiddenOn: ['create'] },
        ] as AnyComponent[];
        const store = renderForm({ title: 'Hello', published: false, published_at: null, word_count: 3 }, schema);
        expect((await screen.findByRole('group', { name: 'Words' })).textContent).toContain('3');
        expect(store.current.values).not.toHaveProperty('word_count');
        cleanup();
        renderForm(undefined, schema);
        expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
    });
});

describe('FormRenderer layout', () => {
    /** The custom properties that the element sets, by name. */
    function properties(element: HTMLElement) {
        return Object.fromEntries(Array.from(element.style, (name) => [name, element.style.getPropertyValue(name)]));
    }

    /** The grid item that holds the control labelled `label`. */
    function item(label: string) {
        return screen.getByLabelText(label).closest<HTMLElement>('[data-slot="grid"] > *')!;
    }

    it('lays components without columns out in two columns from an md container up, which each spans unless it sets its span', () => {
        renderForm();
        const form = document.querySelector<HTMLElement>('[data-slot="grid"]')!;
        expect(form.parentElement!.className).toBe('@container');
        expect(form.className).toContain('grid-cols-(--grid-columns) @md:grid-cols-(--grid-columns-md)');
        expect(form.className).not.toContain('@sm:');
        expect(properties(form)).toEqual({
            '--grid-columns': 'repeat(1, minmax(0, 1fr))',
            '--grid-columns-md': 'repeat(2, minmax(0, 1fr))',
        });
        expect(item('Title').className).toBe('min-w-0 col-(--grid-column)');
        expect(properties(item('Title'))).toEqual({ '--grid-column': '1 / -1' });
    });

    it("sets the form's columns at the container sizes where they change", () => {
        renderForm(undefined, components.slice(0, 1), { default: 1, md: 2, xl: 3 });
        expect(properties(document.querySelector<HTMLElement>('[data-slot="grid"]')!)).toEqual({
            '--grid-columns': 'repeat(1, minmax(0, 1fr))',
            '--grid-columns-md': 'repeat(2, minmax(0, 1fr))',
            '--grid-columns-xl': 'repeat(3, minmax(0, 1fr))',
        });
        expect(properties(item('Title'))).toEqual({ '--grid-column': '1 / -1' });
    });

    it("places and orders a grid's components by container size, within its columns", () => {
        const schema = [
            {
                component: 'Grid',
                columns: { md: 2, lg: 3 },
                children: [
                    { component: 'TextInput', name: 'title', label: 'Title', required: false },
                    {
                        component: 'TextInput',
                        name: 'slug',
                        label: 'Slug',
                        required: false,
                        columnSpan: { default: 'full', lg: 1 },
                        columnStart: { md: 2 },
                    },
                    {
                        component: 'TextInput',
                        name: 'code',
                        label: 'Code',
                        required: false,
                        columnSpan: { sm: 5 },
                        columnOrder: { md: -1 },
                    },
                ],
            },
        ] as AnyComponent[];
        renderForm(undefined, schema);
        const grid = item('Title').parentElement!;
        expect(grid.className).toContain('grid-cols-(--grid-columns) @md:grid-cols-(--grid-columns-md)');
        expect(properties(grid)).toEqual({
            '--grid-columns': 'repeat(1, minmax(0, 1fr))',
            '--grid-columns-md': 'repeat(2, minmax(0, 1fr))',
            '--grid-columns-lg': 'repeat(3, minmax(0, 1fr))',
        });
        expect(properties(item('Title'))).toEqual({
            '--grid-column': '1 / -1',
            '--grid-column-md': 'span 1 / span 1',
        });
        expect(item('Slug').className).toBe('min-w-0 col-(--grid-column) @md:col-(--grid-column-md)');
        expect(properties(item('Slug'))).toEqual({ '--grid-column': '1 / -1', '--grid-column-md': '2 / span 1' });
        expect(properties(item('Code'))).toEqual({
            '--grid-column': '1 / -1',
            '--grid-order': '0',
            '--grid-order-md': '-1',
        });
    });

    it('puts the label beside the input of a field that asks, and of each field in a layout that asks', () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            { component: 'TextInput', name: 'slug', label: 'Slug', required: false, inlineLabel: true },
            {
                component: 'Section',
                heading: 'Contact',
                inlineLabel: true,
                children: [{ component: 'TextInput', name: 'email', label: 'Email', required: false }],
            },
        ] as AnyComponent[];
        renderForm(undefined, schema);
        const inline = '@sm:[&>[role=group]]:grid @sm:[&>[role=group]]:grid-cols-3';
        expect(item('Title').className).not.toContain(inline);
        expect(item('Slug').className).toContain(inline);
        expect(item('Email').className).toContain(inline);
    });
});

describe('FormRenderer groups, fieldsets and callouts', () => {
    const schema = [
        { component: 'Toggle', name: 'published', label: 'Published', required: false },
        {
            component: 'Group',
            visibleWhen: published,
            children: [
                {
                    component: 'TextInput',
                    name: 'title',
                    label: 'Title',
                    required: true,
                    visibleWhen: published,
                },
                {
                    component: 'Callout',
                    heading: 'Saving publishes the post',
                    description: 'Readers see it at once.',
                    status: 'warning',
                },
            ],
        },
        {
            component: 'Fieldset',
            label: 'Stats',
            columns: { sm: 2 },
            hiddenOn: ['create'],
            children: [
                { component: 'TextInput', name: 'views', label: 'Views', required: false, hiddenOn: ['create'] },
            ],
        },
    ] as AnyComponent[];

    it("hides a group and its callout while the group's condition fails, keeping them mounted", () => {
        const store = renderForm(undefined, schema);
        const notice = screen.getByRole('note', { hidden: true });
        expect(notice.closest('[hidden]')).not.toBeNull();
        expect(screen.getByLabelText('Title').closest('[hidden]')).not.toBeNull();
        expect(screen.queryByLabelText('Views')).toBeNull();
        expect(store.current.fields.map(({ name }) => name)).toEqual(['published', 'title']);

        fireEvent.click(screen.getByRole('switch'));
        expect(notice.closest('[hidden]')).toBeNull();
        expect(screen.getByRole('heading', { level: 3 }).textContent).toBe('Warning: Saving publishes the post');
        expect(notice.textContent).toContain('Readers see it at once.');
    });

    it('shows a fieldset as a group named by its legend', () => {
        renderForm({ published: false, title: 'A', views: 3 }, schema);
        const stats = screen.getByRole('group', { name: 'Stats' });
        expect(stats.tagName).toBe('FIELDSET');
        expect(screen.getByLabelText('Views')).toHaveProperty('value', '3');
    });
});
