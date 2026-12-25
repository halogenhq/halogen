// @vitest-environment jsdom
import type { Component, FormStore, FormValues, ResourceRecord, ResponsiveCount } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent, html, textOf } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import FormCard from '@/components/patterns/form-card.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';
import { opened } from '@/test/form';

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
] as Component[];

function renderForm(
    record?: ResourceRecord,
    schema: Component[] = components,
    columns?: ResponsiveCount,
    draft?: FormValues,
) {
    const store: { current?: FormStore } = {};
    const Form = component(() => {
        store.current = useFormStore(() => ({
            components: schema,
            operation: record ? 'edit' : 'create',
            record,
            draft,
        }));
        return () => part(FormRenderer, { store: store.current!, resourceUrl: '/admin/posts', columns: columns! });
    });
    draw(() => part(Form));
    return opened(store.current!);
}

describe('FormRenderer', () => {
    it('shows and requires a field while its condition holds, from the store alone', async () => {
        const store = renderForm();
        const publishedAt = await screen.findByLabelText('Published at');
        expect(publishedAt.closest('[hidden]')).not.toBeNull();
        expect(publishedAt).toHaveProperty('disabled', true);

        await fireEvent.click(screen.getByRole('switch'));
        expect(store.current.values.published).toBe(true);
        expect(publishedAt.closest('[hidden]')).toBeNull();
        expect(publishedAt).toHaveProperty('disabled', false);
        expect(publishedAt).toHaveProperty('required', true);

        await fireEvent.click(screen.getByRole('switch'));
        expect(publishedAt.closest('[hidden]')).not.toBeNull();
    });

    it("draws a field's label and helper text before its control's code has loaded, and leaves them in place", async () => {
        renderForm(undefined, [
            { component: 'TagsInput', name: 'tags', label: 'Tags', required: false, helperText: 'At most five.' },
        ] as Component[]);
        const label = await screen.findByText('Tags');
        const helper = screen.getByText('At most five.');
        const control = await screen.findByLabelText('Tags');
        expect(screen.getByText('Tags')).toBe(label);
        expect(screen.getByText('At most five.')).toBe(helper);
        expect(control.getAttribute('aria-describedby')).toContain(helper.id);
    });

    it('names the zone of several fields once, after the last, and by field across a clock change', async () => {
        const picker = (name: string, label: string) =>
            ({ component: 'DateTimePicker', name, label, required: false, timezone: 'Europe/Berlin' }) as Component;
        const store = renderForm({ opens_at: '2027-01-10T09:00:00Z', closes_at: '2027-01-20T09:00:00Z' }, [
            picker('opens_at', 'Opens at'),
            picker('closes_at', 'Closes at'),
        ]);
        const zone = await screen.findByText((_, line) => !!line?.id && line.textContent === 'GMT+1');
        expect(textOf(screen.getByRole('tooltip', { hidden: true }))).toBe('Europe/Berlin');
        expect(screen.getByText('Time zone')).toBeTruthy();
        for (const name of ['Opens at', 'Closes at'])
            expect((await screen.findByRole('textbox', { name })).getAttribute('aria-describedby')).toContain(zone.id);
        await act(() => store.store.setValue('closes_at', '2027-07-20T09:00:00Z'));
        expect([...zone.children].map((line) => line.textContent)).toEqual(['Opens at: GMT+1', 'Closes at: GMT+2']);
    });

    it('is dirty once a value differs from the one it started with', async () => {
        const store = renderForm({ title: 'Hello', published: false, published_at: null });
        expect(store.current.isDirty).toBe(false);
        await fireEvent.input(screen.getByLabelText('Title'), 'Hello!');
        expect(store.current.isDirty).toBe(true);
        await fireEvent.input(screen.getByLabelText('Title'), 'Hello');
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
        } as Component;
        // The editor reads a list item's text as a paragraph, `<li><p>One</p></li>`.
        const store = renderForm({ description: '<p>Hello</p><ul><li>One</li></ul>' }, [description]);
        await screen.findByRole('textbox', { name: 'Description' });
        await act(async () => {});
        expect(store.current.values.description).toBe('<p>Hello</p><ul><li>One</li></ul>');
        expect(store.current.isDirty).toBe(false);
    });

    it("starts from a restored draft, unsaved, over the record's values", async () => {
        const record = { title: 'Hello', published: false, published_at: null };
        const store = renderForm(record, components, undefined, { title: 'Hello, draft' });
        expect(screen.getByLabelText('Title')).toHaveProperty('value', 'Hello, draft');
        expect(store.current.values.published).toBe(false);
        expect(store.current.isDirty).toBe(true);
        await fireEvent.input(screen.getByLabelText('Title'), 'Hello');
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
        ] as Component[];
        renderForm({ code: 'x' }, cycle);
        const code = screen.getByLabelText('Code');
        expect(code.getAttribute('aria-describedby')).toBe('code-error');
        expect(code).toHaveProperty('disabled', true);
        expect(document.getElementById('code-error')?.textContent).toBe(
            "This field can't be worked out. Tell an admin.",
        );
    });

    it('shows disabled and read-only fields, which submit nothing, and describes a field by its hint', async () => {
        const schema = [
            { component: 'TextInput', name: 'code', label: 'Code', required: false, readOnly: true, hint: 'Fixed' },
            { component: 'Toggle', name: 'pinned', label: 'Pinned', required: false, readOnly: true },
            { component: 'Textarea', name: 'notes', label: 'Notes', required: false, disabledOn: ['edit'] },
            { component: 'TextInput', name: 'title', label: 'Title', required: false, hiddenLabel: true },
        ] as Component[];
        const store = renderForm({ code: 'A1', pinned: true, notes: 'n', title: 'T' }, schema);
        const code = screen.getByLabelText('Code');
        expect([code.hasAttribute('readonly'), code.hasAttribute('disabled')]).toEqual([true, false]);
        expect(code.getAttribute('aria-describedby')).toBe('code-hint');
        expect(textOf(document.getElementById('code-hint'))).toBe('Fixed');
        expect(screen.getByRole('switch').hasAttribute('data-disabled')).toBe(true);
        expect(await screen.findByLabelText('Notes')).toHaveProperty('disabled', true);
        expect(screen.getByText('Title').className).toContain('sr-only');
        expect(store.current.submitted).toEqual({ title: 'T' });
    });

    it("draws a related record's layout as a form of its own, and leaves it out of the form while it hides", async () => {
        const schema = [
            { component: 'TextInput', name: 'email', label: 'Email', required: false },
            { component: 'Toggle', name: 'known', label: 'Known', required: false },
            {
                component: 'Fieldset',
                label: 'Customer',
                columns: {},
                relationship: { name: 'customer', key: 'id', label: 'Customer' },
                visibleWhen: { op: 'isTrue', field: 'known' },
                children: [
                    { component: 'TextInput', name: 'email', label: 'Email', required: true },
                    {
                        component: 'TextInput',
                        name: 'phone',
                        label: 'Phone',
                        required: false,
                        visibleWhen: { op: 'filled', field: 'email' },
                    },
                ],
            },
        ] as Component[];
        const ada = { id: 7, email: 'ada@example.com', phone: '1' };
        const store = renderForm({ email: 'shop@example.com', known: true, customer: ada }, schema);
        const email = document.getElementById('customer.email') as HTMLInputElement;
        expect(email.value).toBe('ada@example.com');
        await fireEvent.input(email, '');
        expect(store.current.values).toMatchObject({ email: 'shop@example.com', customer: { id: 7, email: '' } });
        expect(document.getElementById('customer.phone')?.closest('[hidden]')).not.toBeNull();

        await fireEvent.click(screen.getByRole('switch'));
        expect(screen.getByText('Customer').closest('[hidden]')).not.toBeNull();
        expect(store.current.submitted).toEqual({ email: 'shop@example.com', known: false });
    });

    it('focuses the field with autofocus when the page opens', () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            { component: 'TextInput', name: 'code', label: 'Code', required: false, autofocus: true },
        ] as Component[];
        renderForm(undefined, schema);
        expect(document.activeElement).toBe(screen.getByLabelText('Code'));
    });

    it("keeps the focus on the field it is told to focus through the page's initial navigate", async () => {
        const schema = [
            { component: 'TextInput', name: 'email', label: 'Email', required: false, autofocus: true },
            { component: 'TextInput', name: 'password', label: 'Password', required: false },
        ] as Component[];
        const Form = component(() => {
            const store = useFormStore(() => ({ components: schema, operation: 'create' }));
            return () => part(FormRenderer, { store, resourceUrl: '/admin/login', autofocus: 'password' });
        });
        draw(() => part(Form));
        expect(document.activeElement).toBe(screen.getByLabelText('Password'));
        await act(() => {
            document.dispatchEvent(
                new CustomEvent('inertia:navigate', { detail: { page: {}, type: 'initial', visitId: 'v' } }),
            );
        });
        expect(document.activeElement).toBe(screen.getByLabelText('Password'));
    });

    it('derives a slug from the title until the user edits the slug', async () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            {
                component: 'TextInput',
                name: 'slug',
                label: 'Slug',
                required: false,
                deriveFrom: { field: 'title', using: 'slug' },
            },
        ] as Component[];
        const store = renderForm(undefined, schema);
        await fireEvent.input(screen.getByLabelText('Title'), 'Hello World');
        expect(store.current.values.slug).toBe('hello-world');
        await fireEvent.input(screen.getByLabelText('Slug'), 'hi');
        await fireEvent.input(screen.getByLabelText('Title'), 'Hello again');
        expect(store.current.values).toEqual({ title: 'Hello again', slug: 'hi' });

        cleanup();
        const edited = renderForm({ title: 'News', slug: 'latest' }, schema);
        await fireEvent.input(screen.getByLabelText('Title'), 'Old news');
        expect(edited.current.values.slug).toBe('latest');
        cleanup();
        const derived = renderForm({ title: 'News', slug: 'news' }, schema);
        await fireEvent.input(screen.getByLabelText('Title'), 'Old news');
        expect(derived.current.values.slug).toBe('old-news');
    });

    // A create form that a select's search opens starts from the name the user typed, as if typed into the form.
    it("derives a slug from a draft's title, which the slug follows on, unless the draft holds a slug", async () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            {
                component: 'TextInput',
                name: 'slug',
                label: 'Slug',
                required: false,
                deriveFrom: { field: 'title', using: 'slug' },
            },
        ] as Component[];
        const store = renderForm(undefined, schema, undefined, { title: 'Web Assembly' });
        expect(store.current.values).toEqual({ title: 'Web Assembly', slug: 'web-assembly' });
        await fireEvent.input(screen.getByLabelText('Title'), 'WASM');
        expect(store.current.values.slug).toBe('wasm');
        cleanup();
        const kept = renderForm(undefined, schema, undefined, { title: 'Web Assembly', slug: 'wasm' });
        expect(kept.current.values.slug).toBe('wasm');
    });

    it("shows an entry's value from the record, which the form never submits", async () => {
        const schema = [
            ...components,
            { component: 'TextEntry', name: 'word_count', label: 'Words', hiddenOn: ['create'] },
        ] as Component[];
        const store = renderForm({ title: 'Hello', published: false, published_at: null, word_count: 3 }, schema);
        expect((await screen.findByRole('group', { name: 'Words' })).textContent).toContain('3');
        expect(store.current.values).not.toHaveProperty('word_count');
        cleanup();
        renderForm(undefined, schema);
        expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
    });
});

describe('FormRenderer layout', () => {
    function properties(element: HTMLElement) {
        return Object.fromEntries(Array.from(element.style, (name) => [name, element.style.getPropertyValue(name)]));
    }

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
        ] as Component[];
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

    it('starts the controls of a row at one height, whatever their headings and affixes hold (B9)', () => {
        const schema = [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            { component: 'TextInput', name: 'slug', label: 'Slug', required: true, hint: 'In the URL', prefix: '/' },
            {
                component: 'DateTimePicker',
                name: 'published_at',
                label: 'Published at',
                required: false,
                withoutTime: true,
                inputWidth: '10rem',
            },
        ] as Component[];
        renderForm(undefined, schema);
        const heading = (label: string) => screen.getByText(label, { selector: 'label' }).closest('div')!;
        // Each heading is a row one label line high at least, which the mark, the hint and its icons never grow.
        for (const label of ['Title', 'Slug', 'Published at']) expect(heading(label).className).toContain('min-h-5');
        expect(screen.getByText('In the URL').parentElement!.className).toContain('h-5');
        // A row too narrow for the label and the hint, as an inline label's column, wraps the hint under the label.
        expect(heading('Slug').className).toContain('flex-wrap');
        expect(heading('Slug').querySelector('[aria-hidden="true"]')!.className).toContain('leading-none');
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
        ] as Component[];
        renderForm(undefined, schema);
        // Core's `inline-label` lays the label beside the control, on the field and on each field of the layout.
        expect(item('Title').className.split(' ')).not.toContain('inline-label');
        expect(item('Slug').className.split(' ')).toContain('inline-label');
        expect(item('Email').className.split(' ')).toContain('inline-label');
    });
});

describe("FormRenderer's page template", () => {
    const sections = [
        { component: 'TextInput', name: 'title', label: 'Title', required: false },
        { component: 'TextInput', name: 'slug', label: 'Slug', required: false },
        {
            component: 'Section',
            heading: 'Publishing',
            columns: { default: 1, md: 2 },
            children: [
                { component: 'TextInput', name: 'kicker', label: 'Kicker', required: false },
                { component: 'TextInput', name: 'byline', label: 'Byline', required: false },
            ],
        },
        { component: 'TextInput', name: 'note', label: 'Note', required: false },
    ] as Component[];

    function renderIn(place: 'page' | 'modal', schema: Component[] = sections) {
        const Form = component(() => {
            const store = useFormStore(() => ({ components: schema, operation: 'create' }));
            return () =>
                place === 'page'
                    ? part(FormRenderer, { store, resourceUrl: '/admin/posts', fillsPage: true })
                    : part(FormRenderer, { store, resourceUrl: '/admin/posts', columns: {} });
        });
        draw(() => part(Form));
    }

    const card = (label: string) => screen.getByLabelText(label).closest('[data-halogen-card]');

    it('holds the components that no section holds in a card of their own, each run apart, on a page (U7)', () => {
        renderIn('page');
        expect(card('Title')).not.toBeNull();
        expect(card('Slug')).toBe(card('Title'));
        expect(card('Kicker')).not.toBe(card('Title'));
        expect(card('Note')).not.toBe(card('Title'));
        expect(card('Note')).not.toBe(card('Kicker'));
        // The section is a card of the page, never a card in a card.
        expect(card('Kicker')?.parentElement?.closest('[data-halogen-card]')).toBeNull();
    });

    it('draws a toggle that spans an aside section as a row of its card, and one in a column as it is', () => {
        const toggle = (name: string, props = {}) => ({
            component: 'Toggle',
            name,
            label: name,
            required: false,
            ...props,
        });
        const full = { columnSpan: { default: 'full' } };
        const columns = { default: 1, md: 2 };
        renderIn('page', [
            {
                component: 'Section',
                heading: 'A',
                aside: true,
                columns,
                children: [toggle('row', full), toggle('cell')],
            },
            { component: 'Section', heading: 'B', columns, children: [toggle('plain', full)] },
        ] as Component[]);
        const row = (name: string) =>
            !!screen.getByRole('switch', { name }).closest('[data-halogen-field]')?.classList.contains('toggle-row');
        expect([row('row'), row('cell'), row('plain')]).toEqual([true, false, false]);
    });

    it('adds no card around the components of a form in a modal, which is their frame', () => {
        renderIn('modal');
        expect(card('Title')).toBeNull();
        expect(card('Note')).toBeNull();
    });

    it("parts a form card's sections by a line, but not from one that hides", async () => {
        const schema = [
            { component: 'Toggle', name: 'published', label: 'Published', required: false },
            { ...sections.find(({ component }) => component === 'Section')!, visibleWhen: published },
            {
                component: 'Section',
                heading: 'More',
                children: [{ component: 'TextInput', name: 'more', label: 'More', required: false }],
            },
        ] as Component[];
        const Form = component(() => {
            const store = useFormStore(() => ({ components: schema, operation: 'create' }));
            return () =>
                part(FormCard, { footer: html('<span></span>') }, () => [
                    part(FormRenderer, { store, resourceUrl: '/admin/profile', fillsPage: true }),
                ]);
        });
        draw(() => part(Form));
        expect(document.querySelectorAll('[data-halogen-card]').length).toBe(1);
        expect(screen.getAllByRole('separator', { hidden: true }).length).toBe(1);
        await fireEvent.click(screen.getByLabelText('Published'));
        expect(screen.getAllByRole('separator', { hidden: true }).length).toBe(2);
    });

    it("lays a section's columns out by the section's own width: two on a page and one in a 448 px modal", () => {
        for (const place of ['page', 'modal'] as const) {
            renderIn(place);
            const grid = screen.getByLabelText('Kicker').closest<HTMLElement>('[data-slot="grid"]')!;
            // The grid reads its own container, inside the section's body, whatever the window's width.
            expect(grid.parentElement!.className).toBe('@container');
            expect(grid.closest('[data-slot="card-content"]')).not.toBeNull();
            expect(grid.className).toContain('grid-cols-(--grid-columns) @md:grid-cols-(--grid-columns-md)');
            expect(grid.style.getPropertyValue('--grid-columns')).toBe('repeat(1, minmax(0, 1fr))');
            expect(grid.style.getPropertyValue('--grid-columns-md')).toBe('repeat(2, minmax(0, 1fr))');
            expect(grid.className).not.toMatch(/(^|\s)(sm|md|lg|xl):/);
            cleanup();
        }
    });

    it("spaces its fields by the density's field gaps", () => {
        renderIn('page');
        const grid = screen.getByLabelText('Kicker').closest<HTMLElement>('[data-slot="grid"]')!;
        expect(grid.className).toContain('gap-x-4 gap-y-5');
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
    ] as Component[];

    it("hides a group and its callout while the group's condition fails, keeping them mounted", async () => {
        const store = renderForm(undefined, schema);
        const notice = screen.getByRole('note', { hidden: true });
        expect(notice.closest('[hidden]')).not.toBeNull();
        expect(screen.getByLabelText('Title').closest('[hidden]')).not.toBeNull();
        expect(screen.queryByLabelText('Views')).toBeNull();
        expect(store.current.fields.map(({ name }) => name)).toEqual(['published', 'title']);

        await fireEvent.click(screen.getByRole('switch'));
        expect(notice.closest('[hidden]')).toBeNull();
        expect(screen.getByRole('heading', { level: 3 }).textContent).toBe('Warning: Saving publishes the post');
        expect(notice.textContent).toContain('Readers see it at once.');
    });

    it('shows a fieldset as a group named by its legend', () => {
        renderForm({ published: false, title: 'A', views: 3 }, schema);
        const stats = screen.getByRole('group', { name: 'Stats' });
        expect(stats.tagName).toBe('FIELDSET');
        // WebKit would stretch the legend across the flex column, and the border's gap for it with it.
        expect(stats.querySelector(':scope > legend')!.className.split(' ')).toContain('w-fit');
        expect(screen.getByLabelText('Views')).toHaveProperty('value', '3');
    });

    it("sets a borderless fieldset's legend as far off its first field as the fieldset's gap", () => {
        const borderless = schema.map((component) =>
            component.component === 'Fieldset' ? { ...component, contained: false } : component,
        ) as Component[];
        renderForm({ published: false, title: 'A', views: 3 }, borderless);
        const stats = screen.getByRole('group', { name: 'Stats' });
        // A legend is no item of the fieldset's flex column, so the gap doesn't reach it.
        expect(stats.className.split(' ')).toContain('gap-3');
        expect(stats.querySelector(':scope > legend')!.className.split(' ')).toContain('mb-3');
    });
});

describe('FormRenderer on the View page', () => {
    it('labels the fields that keep their control and the entries as it labels the fields it shows as values', async () => {
        const schema = [
            { component: 'TextInput', name: 'name', label: 'Name', required: false },
            { component: 'FileUpload', name: 'avatar', label: 'Avatar', required: false, avatar: true, image: true },
            { component: 'TextEntry', name: 'email_verified_at', label: 'Email verified' },
            {
                component: 'Repeater',
                name: 'beats',
                label: 'Beats',
                required: false,
                default: [],
                columns: {},
                children: [{ component: 'TextInput', name: 'name', label: 'Beat', required: false }],
            },
        ] as Component[];
        const View = component(() => {
            const values = { name: 'Bao Le', avatar: null, email_verified_at: null, beats: [] };
            const store = useFormStore(() => ({ components: schema, operation: 'view', record: values }));
            return () => part(FormRenderer, { store, resourceUrl: '/admin/staff' });
        });
        const { container } = draw(() => part(View));
        // The lazy fields draw their label over a placeholder until their code loads.
        await waitFor(() => expect(container.querySelector('.animate-pulse')).toBeNull());
        expect(screen.getByText('Beats').tagName).toBe('LEGEND');
        for (const text of ['Name', 'Avatar', 'Email verified', 'Beats']) {
            const classes = screen.getByText(text).className.split(' ');
            expect(classes, text).toEqual(expect.arrayContaining(['text-xs', 'text-muted-foreground']));
        }
    });
});
