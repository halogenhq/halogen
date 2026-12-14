// @vitest-environment jsdom
import { isPresented, type FieldBase, type PresentedField, type Select, type TreeSelect } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FieldValue } from '@/components/entries/field-value';
import { SelectField } from '@/components/fields/select';
import { nest, TreeSelectField } from '@/components/fields/tree-select';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

const base: FieldBase = { name: 'reviewer_id', label: 'Reviewer', required: false };
const url = '/admin/posts';

/** Renders a select over a value in React state, as the form store holds it, recording what it writes. */
function controlled(initial: FormDataConvertible, component: Select) {
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    function Store() {
        const [value, setValue] = useState(initial);
        return (
            <SelectField
                component={component}
                optionsUrl={url}
                value={value}
                id={component.name}
                disabled={false}
                onChange={(next) => {
                    onChange(next);
                    setValue(next);
                }}
            />
        );
    }
    render(<Store />);
    return onChange;
}

/** Answers every request of Inertia's client with `options`. */
function serve(options: unknown) {
    const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    return request;
}

describe('SelectField', () => {
    it('shows each option with its image, icon and description', async () => {
        controlled(null, {
            ...base,
            options: [
                { value: '1', label: 'Ann', description: 'Section editor', image: '/storage/ann.png' },
                { value: '2', label: 'Bao', icon: 'user' },
            ],
            searchable: true,
        });
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        const ann = await screen.findByRole('option', { name: /Ann/ });
        expect(ann.textContent).toContain('Section editor');
        expect(ann.querySelector('img')?.getAttribute('src')).toBe('/storage/ann.png');
        expect(screen.getByRole('option', { name: /Bao/ }).querySelector('svg')).toBeTruthy();
    });

    it("keeps a nullable column's choice without a clear button when the placeholder isn't selectable", () => {
        controlled('1', {
            ...base,
            options: [{ value: '1', label: 'Ann' }],
            nullable: true,
            withoutSelectablePlaceholder: true,
        });
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
    });

    it('shows its own message when there is no option', async () => {
        controlled(null, { ...base, searchable: true, noOptionsMessage: 'No reviewers yet.' });
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        expect(await screen.findByText('No reviewers yet.')).toBeTruthy();
    });

    it('shows its affixes around the select', () => {
        controlled(null, { ...base, options: [], prefix: 'Room', suffix: 'floor' });
        expect(screen.getByText('Room')).toBeTruthy();
        expect(screen.getByText('floor')).toBeTruthy();
    });

    it('moves a chosen option of a reorderable select, which writes the new order', () => {
        const onChange = controlled(['vi', 'en'], {
            ...base,
            name: 'languages',
            options: [
                { value: 'vi', label: 'Vietnamese' },
                { value: 'en', label: 'English' },
            ],
            multiple: true,
            reorderable: true,
        });
        expect(screen.getByRole('button', { name: 'Move Vietnamese up' })).toHaveProperty('disabled', true);
        fireEvent.click(screen.getByRole('button', { name: 'Move Vietnamese down' }));
        expect(onChange).toHaveBeenLastCalledWith(['en', 'vi']);
    });

    it('keeps the order of a read-only multiple choice', () => {
        controlled(['vi', 'en'], {
            ...base,
            options: [
                { value: 'vi', label: 'Vietnamese' },
                { value: 'en', label: 'English' },
            ],
            multiple: true,
            reorderable: true,
            readOnly: true,
        });
        expect(screen.getByRole('combobox').getAttribute('aria-readonly')).toBe('true');
        expect(screen.queryByRole('button', { name: /Move/ })).toBeNull();
    });

    it('stops offering to create related records at the selection limit', async () => {
        serve([]);
        controlled(['1'], {
            ...base,
            multiple: true,
            maxItems: 1,
            relationship: { titleAttribute: 'name' },
            createOptionForm: true,
        });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Another' } });
        await screen.findByRole('listbox');
        expect(screen.queryByRole('option', { name: /Create/ })).toBeNull();
    });

    it("offers to create a record as the search's last option, and edits the chosen one from inside the field", async () => {
        serve([]);
        const relationship = { titleAttribute: 'name' };
        controlled(null, { ...base, name: 'venue_id', label: 'Venue', relationship, createOptionForm: true });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Toong Hub' } });
        expect(await screen.findByRole('option', { name: 'Create “Toong Hub”' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: /record/ })).toBeNull();
        cleanup();
        controlled('3', { ...base, name: 'venue_id', label: 'Venue', relationship, editOptionForm: true });
        const edit = screen.getByRole('button', { name: 'Edit the record chosen for Venue' });
        // Inside the field's boundary, before the chevron.
        const group = edit.closest('[data-slot=input-group]')!;
        expect(group.contains(screen.getByRole('combobox'))).toBe(true);
        const chevron = screen.getByRole('button', { name: 'Show options' });
        expect(edit.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        cleanup();
        controlled(null, { ...base, name: 'venue_id', label: 'Venue', relationship });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Toong Hub' } });
        await waitFor(() => expect(screen.queryByRole('listbox')).toBeTruthy());
        expect(screen.queryByRole('option', { name: /Create/ })).toBeNull();
    });

    it('opens the create form on Enter, with the name the user typed, and chooses the record it saves', async () => {
        const tag = {
            heading: 'Create tag',
            resource: 'tags',
            resourceUrl: '/admin/tags',
            form: { components: [{ component: 'TextInput', name: 'name', label: 'Name', required: true }] },
            optionLabels: {},
            fileUrls: {},
        };
        const request = vi.fn(async ({ url }: { url: string }) => ({
            data: JSON.stringify(url.endsWith('/option-form') ? tag : []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        controlled([], {
            ...base,
            name: 'tags',
            label: 'Tags',
            multiple: true,
            relationship: { titleAttribute: 'name' },
            createOptionForm: true,
        });
        const input = screen.getByRole('combobox');
        fireEvent.input(input, { target: { value: 'WebAssembly' } });
        await screen.findByRole('option', { name: 'Create “WebAssembly”' });
        fireEvent.keyDown(input, { key: 'Enter' });
        const dialog = await screen.findByRole('dialog', { name: 'Create tag' });
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: `${url}/fields/tags/option-form` }));
        await waitFor(() =>
            expect(within(dialog).getByRole('textbox', { name: /Name/ })).toHaveProperty('value', 'WebAssembly'),
        );
    });

    it('clears its choice with the button between the value and the chevron', () => {
        const options = [{ value: '1', label: 'News' }];
        controlled('1', { ...base, name: 'subcategory_id', label: 'Subcategory', options, nullable: true });
        const trigger = screen.getByRole('combobox');
        // The chevron stays the trigger's last part, at its end, and the clear sits just before it, where a searchable
        // select's input group puts its clear before its chevron button.
        expect(trigger.lastElementChild?.tagName.toLowerCase()).toBe('svg');
        expect(trigger.className).not.toMatch(/\bpe-14\b/);
        expect(screen.getByRole('button', { name: 'Clear' }).className).toContain('end-9');
        cleanup();
        controlled('1', { ...base, name: 'category_id', label: 'Category', options, nullable: true, searchable: true });
        const clear = screen.getByRole('button', { name: 'Clear' });
        const chevron = screen.getByRole('button', { name: 'Show options' });
        expect(clear.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(chevron.className).not.toContain('hidden');
    });

    it('shows a read-only choice as text, which the user may focus but not change', () => {
        const options = [{ value: '1', label: 'An Pham' }];
        controlled('1', { ...base, name: 'user_id', label: 'Author', options, nullable: true, readOnly: true });
        const trigger = screen.getByRole('combobox');
        expect(trigger).toHaveProperty('disabled', false);
        expect(trigger.getAttribute('aria-readonly')).toBe('true');
        expect(trigger.classList).toContain('border-dashed');
        expect(trigger.classList).toContain('bg-transparent!');
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
        cleanup();
        serve([]);
        controlled('1', {
            ...base,
            name: 'user_id',
            label: 'Author',
            relationship: { titleAttribute: 'name' },
            readOnly: true,
            createOptionForm: true,
            editOptionForm: true,
        });
        const input = screen.getByRole('combobox');
        expect(input).toHaveProperty('disabled', false);
        expect(input.closest('[data-slot=input-group]')?.classList).toContain('border-dashed');
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('waits for the typing to pause as long as the field says before it searches', async () => {
        vi.useFakeTimers();
        const request = serve([]);
        controlled(null, {
            ...base,
            relationship: { titleAttribute: 'name', preload: true },
            searchDebounce: 1000,
        });
        await vi.advanceTimersByTimeAsync(0);
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'An' } });
        await vi.advanceTimersByTimeAsync(500);
        expect(request).not.toHaveBeenCalledWith(expect.objectContaining({ params: { search: 'An', page: 1 } }));
        await vi.advanceTimersByTimeAsync(600);
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ params: { search: 'An', page: 1 } }));
    });

    it('finds the options of a search-results select on the server as the user types', async () => {
        vi.useFakeTimers();
        const request = serve([{ value: 'France', label: 'France' }]);
        const onChange = controlled(null, { ...base, name: 'shipping_country', searchable: true, searchResults: true });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'fra' } });
        await vi.advanceTimersByTimeAsync(1000);
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                url: `${url}/fields/shipping_country/options`,
                params: { search: 'fra', page: 1 },
            }),
        );
        vi.useRealTimers();
        fireEvent.click(await screen.findByRole('option', { name: 'France' }));
        expect(onChange).toHaveBeenLastCalledWith('France');
    });

    it('loads the next page of records as the list reaches its end, and says how many there are', async () => {
        const pages: Record<number, { value: string; label: string }[]> = {
            1: [
                { value: '1', label: 'Ann' },
                { value: '2', label: 'Bao' },
            ],
            2: [{ value: '3', label: 'Cy' }],
        };
        const request = vi.fn(async ({ params }: { params: { page: number } }) => ({
            data: JSON.stringify({
                current_page: params.page,
                last_page: 2,
                per_page: 2,
                total: 3,
                data: pages[params.page],
            }),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        controlled(null, { ...base, relationship: { titleAttribute: 'name', preload: true } });
        const input = screen.getByRole('combobox');
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Bao' });
        expect(await screen.findByText('Showing 2 of 3, type to search')).toBeTruthy();
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Cy' });
        expect(request).toHaveBeenLastCalledWith(expect.objectContaining({ params: { page: 2 } }));
        expect(screen.queryByText(/Showing/)).toBeNull();
    });
});

describe('TreeSelectField', () => {
    const categories = [
        { value: '1', label: 'Engineering' },
        { value: '2', label: 'Rust', parent: '1' },
        { value: '3', label: 'Async', parent: '2' },
        { value: '4', label: 'Culture' },
    ];

    it('nests the options under their parents, leaving out those whose parent is missing', () => {
        expect(nest(categories.filter((category) => category.value !== '2'))).toEqual([
            { value: '1', label: 'Engineering' },
            { value: '4', label: 'Culture' },
        ]);
        expect(nest(categories)[0]).toEqual({
            value: '1',
            label: 'Engineering',
            children: [{ value: '2', label: 'Rust', children: [{ value: '3', label: 'Async' }] }],
        });
    });

    it('opens the tree, with the chosen record shown, and writes the record chosen in it', async () => {
        const request = serve(categories);
        const component: TreeSelect = {
            ...base,
            name: 'parent_id',
            label: 'Parent',
            nullable: true,
            relationship: { titleAttribute: 'name', preload: true, ignoreRecord: true },
        };
        const onChange = vi.fn<(value: FormDataConvertible) => void>();
        render(
            <TreeSelectField
                component={component}
                optionsUrl={url}
                optionLabel="Rust"
                recordKey="9"
                value="2"
                id="parent_id"
                disabled={false}
                onChange={onChange}
            />,
        );
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: `${url}/fields/parent_id/options`, params: { record: '9' } }),
            ),
        );
        const trigger = screen.getByRole('button', { name: 'Parent' });
        expect(trigger.textContent).toContain('Rust');
        expect(screen.getByRole('button', { name: 'Clear' }).classList).toContain('end-9');
        // It looks like the other inputs: their boundary, on the card, and on the surface under it in dark mode.
        expect(trigger.classList).toContain('border-input');
        expect(trigger.classList).toContain('bg-card');
        expect(trigger.classList).toContain('dark:bg-transparent');
        expect(trigger.classList).not.toContain('dark:bg-input/30');
        fireEvent.click(trigger);
        const tree = await screen.findByRole('tree', { name: 'Parent' });
        // The branches above the chosen record start expanded, and the others collapsed.
        expect(tree.textContent).toBe('EngineeringRustCulture');
        fireEvent.click(screen.getByRole('treeitem', { name: 'Culture' }));
        expect(onChange).toHaveBeenLastCalledWith('4');
        const clear = screen.getByRole('button', { name: 'Clear' });
        clear.focus();
        fireEvent.click(clear);
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(document.activeElement).toBe(trigger);
    });

    it("shows the chosen record's label on a View page, rather than its key", () => {
        const component = {
            component: 'TreeSelect',
            ...base,
            name: 'parent_id',
            label: 'Parent',
            relationship: { titleAttribute: 'name', preload: true },
        } as PresentedField;
        expect(isPresented(component)).toBe(true);
        render(<FieldValue component={component} value="2" optionLabel="Rust" />);
        expect(screen.getByText('Rust')).toBeTruthy();
        expect(screen.queryByText('2')).toBeNull();
    });
});
