// @vitest-environment jsdom
import type { Component, ResponsiveCount } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent, html } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import FormCard from '@/components/patterns/form-card.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';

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

function renderForm(schema = components, columns?: ResponsiveCount) {
    const Form = component(() => {
        const store = useFormStore(() => ({ components: schema, operation: 'create' }));
        return () => part(FormRenderer, { store, resourceUrl: '/admin/posts', columns: columns! });
    });
    draw(() => part(Form));
}

describe('FormRenderer', () => {
    it("draws a field's label and helper text before its control's code has loaded, and leaves them in place", async () => {
        renderForm([
            { component: 'TagsInput', name: 'tags', label: 'Tags', required: false, helperText: 'At most five.' },
        ] as Component[]);
        const label = await screen.findByText('Tags');
        const helper = screen.getByText('At most five.');
        const control = await screen.findByLabelText('Tags');
        expect(screen.getByText('Tags')).toBe(label);
        expect(screen.getByText('At most five.')).toBe(helper);
        expect(control.getAttribute('aria-describedby')).toContain(helper.id);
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
        expect(properties(form)).toEqual({
            '--grid-columns': 'repeat(1, minmax(0, 1fr))',
            '--grid-columns-md': 'repeat(2, minmax(0, 1fr))',
        });
        expect(properties(item('Title'))).toEqual({ '--grid-column': '1 / -1' });
    });

    it("sets the form's columns at the container sizes where they change", () => {
        renderForm(components.slice(0, 1), { default: 1, md: 2, xl: 3 });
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
        renderForm(schema);
        const grid = item('Title').parentElement!;
        expect(properties(grid)).toEqual({
            '--grid-columns': 'repeat(1, minmax(0, 1fr))',
            '--grid-columns-md': 'repeat(2, minmax(0, 1fr))',
            '--grid-columns-lg': 'repeat(3, minmax(0, 1fr))',
        });
        expect(properties(item('Title'))).toEqual({
            '--grid-column': '1 / -1',
            '--grid-column-md': 'span 1 / span 1',
        });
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
        ] as Component[];
        renderForm(schema);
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
            expect(grid.closest('[data-slot="card-content"]')).not.toBeNull();
            expect(grid.style.getPropertyValue('--grid-columns')).toBe('repeat(1, minmax(0, 1fr))');
            expect(grid.style.getPropertyValue('--grid-columns-md')).toBe('repeat(2, minmax(0, 1fr))');
            cleanup();
        }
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
