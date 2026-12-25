// @vitest-environment jsdom
import type { FieldBase, Select, SelectOption } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SelectField as BareSelectField } from '@/components/fields/select';
import { base, classes, type Contract, controlled, field, options, framed } from '@/test/fields';
import { announced, checkCombobox, serveOptions, vietnamese } from '@/test/combobox';

const SelectField = framed(BareSelectField);

afterEach(() => {
    cleanup();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

const reviewer: FieldBase = { name: 'reviewer_id', label: 'Reviewer', required: false };
const url = '/admin/posts';

function renderSelect(initial: FormDataConvertible, component: Select) {
    return controlled(initial, (props) => <SelectField component={component} optionsUrl={url} {...props} />, {
        id: component.name,
    }).onChange;
}

describe('SelectField', () => {
    it('shows the chosen option and writes another', async () => {
        const component = { ...base, options };
        const { onChange } = controlled('draft', (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const trigger = screen.getByRole('combobox');
        expect(trigger.textContent).toContain('Draft');
        expect(screen.getByText('Draft').className, 'a narrow box ends its text in an ellipsis').toContain('truncate');
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        expect(trigger.textContent).toContain('Published');
    });

    it('clears the choice of a nullable column with the button beside it', () => {
        const component = { ...base, options, nullable: true };
        const { onChange } = controlled('draft', (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Clear' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
    });

    it("draws a plain and a searchable select's clear at one size, and every select's text at the inputs' size on a phone", () => {
        const look = (component: Select) => {
            controlled('draft', (props) => <SelectField component={component} optionsUrl={url} {...props} />);
            const clear = screen.getByRole('button', { name: 'Clear' }).dataset.size;
            const trigger = screen.getByRole('combobox').className.split(' ');
            cleanup();
            return { clear, trigger };
        };
        const plain = look({ ...base, options, nullable: true } as Select);
        const searchable = look({ ...base, options, nullable: true, searchable: true } as Select);
        expect(plain.clear).toBe(searchable.clear);
        expect(plain.trigger).toContain('max-md:text-base');
        expect(searchable.trigger).toContain('text-base');
        controlled(['draft'], (props) => (
            <SelectField component={{ ...base, options, multiple: true } as Select} optionsUrl={url} {...props} />
        ));
        expect(screen.getByRole('combobox').className.split(' ')).toContain('max-md:text-base');
    });

    it('writes a list from a multiple select', async () => {
        const component = { ...base, options, multiple: true };
        const { onChange } = controlled(['draft'], (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('combobox'));
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
    });

    it('writes the option chosen from a search', async () => {
        const component = { ...base, options, searchable: true };
        const { onChange } = controlled(null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const input = screen.getByRole('combobox');
        fireEvent.input(input, { target: { value: 'Pub' } });
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        expect(screen.queryByRole('option', { name: 'Draft' })).toBeNull();
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
    });

    it('writes the list chosen from a search', async () => {
        const component = { ...base, options, searchable: true, multiple: true };
        const { onChange } = controlled(['published'], (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        fireEvent.click(await screen.findByRole('option', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['published', 'draft']);
    });

    it("writes the related records chosen from the server's search, starting with their preloaded labels", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = { ...base, name: 'tags', multiple: true, relationship: { titleAttribute: 'name' } };
        const { onChange } = controlled(['7'], (props) => (
            <SelectField
                component={component}
                optionsUrl={url}
                optionLabel={[{ value: '7', label: 'Rust' }]}
                {...props}
            />
        ));
        expect(screen.getByText('Rust')).toBeTruthy();
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        fireEvent.click(await screen.findByRole('option', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['7', 'draft']);
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: `${url}/fields/tags/options` }));
        vi.restoreAllMocks();
    });

    it('shows option groups under their headings and keeps disabled options from being chosen', async () => {
        const component = {
            ...base,
            options: [{ value: 'any', label: 'Anywhere' }],
            optionGroups: [{ label: 'France', options: [{ value: 'paris', label: 'Paris' }] }],
            disabledOptions: ['any'],
        };
        const { onChange } = controlled(null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('combobox'));
        expect(await screen.findByText('France')).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Anywhere' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(screen.getByRole('option', { name: 'Paris' }));
        expect(onChange).toHaveBeenLastCalledWith('paris');
    });

    it('offers no more options once a multiple select holds its most', async () => {
        const component = { ...base, options, multiple: true, maxItems: 1 };
        controlled(['draft'], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.click(screen.getByRole('combobox'));
        const published = await screen.findByRole('option', { name: 'Published' });
        expect(published.getAttribute('aria-disabled')).toBe('true');
        expect(screen.getByRole('option', { name: 'Draft' }).getAttribute('aria-disabled')).toBeNull();
    });

    it('writes booleans from a boolean select', async () => {
        const component = { ...base, boolean: true };
        const { onChange } = controlled(true, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const trigger = screen.getByRole('combobox');
        expect(trigger.textContent).toContain('Yes');
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'No' }));
        expect(onChange).toHaveBeenLastCalledWith(false);
    });

    it('preloads the related records, leaving out the record being edited', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = {
            ...base,
            name: 'parent_id',
            relationship: { titleAttribute: 'name', preload: true, ignoreRecord: true },
        };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} recordKey="4" {...props} />);
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: `${url}/fields/parent_id/options`, params: { record: '4', page: 1 } }),
            ),
        );
        vi.restoreAllMocks();
    });

    it('shows each option with its image, icon and description', async () => {
        renderSelect(null, {
            ...reviewer,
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
        renderSelect('1', {
            ...reviewer,
            options: [{ value: '1', label: 'Ann' }],
            nullable: true,
            withoutSelectablePlaceholder: true,
        });
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
    });

    it('shows its own message when there is no option', async () => {
        renderSelect(null, { ...reviewer, searchable: true, emptyMessage: 'No reviewers yet.' });
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        expect(await screen.findByText('No reviewers yet.')).toBeTruthy();
    });

    it('says that a list without a search has no options', async () => {
        renderSelect(null, { ...reviewer, options: [], emptyMessage: 'No reviewers yet.' });
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        const option = await screen.findByRole('option', { name: 'No reviewers yet.' });
        expect(option.getAttribute('aria-disabled')).toBe('true');
    });

    it('selects the chosen label as its list opens, so that typing replaces it, but not what opened it by typing', async () => {
        renderSelect('1', { ...reviewer, options: [{ value: '1', label: 'Ann' }], searchable: true });
        const input = screen.getByRole<HTMLInputElement>('combobox');
        input.setSelectionRange(3, 3);
        fireEvent.click(input);
        expect([input.selectionStart, input.selectionEnd]).toEqual([0, 3]);
        fireEvent.keyDown(input, { key: 'Escape' });
        input.focus();
        fireEvent.change(input, { target: { value: 'A' } });
        await screen.findByRole('option', { name: 'Ann' });
        expect(input.selectionStart).toBe(input.selectionEnd);
    });

    it('says that a search failed beside the options found before', async () => {
        serveOptions([{ value: '1', label: 'Ann' }]);
        renderSelect(null, { ...reviewer, relationship: { titleAttribute: 'name' } });
        const input = screen.getByRole('combobox');
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Ann' });
        vi.mocked(http.getClient).mockReturnValue({
            request: async () => Promise.reject(new Error('offline')),
        } as never);
        fireEvent.input(input, { target: { value: 'B' } });
        const note = () => document.querySelector('[data-slot="combobox-status"]')?.textContent;
        await waitFor(() => expect(note()).toBe("Couldn't load the options. Try again."), { timeout: 3000 });
        expect(screen.getByRole('option', { name: 'Ann' })).toBeTruthy();
    });

    it.each([
        ['a plain', {}, null, '[data-slot=select-trigger]'],
        ['a searchable', { searchable: true }, null, '[data-slot=input-group]'],
        ['a multiple', { multiple: true, searchable: true }, ['draft'], '[data-slot=combobox-chips]'],
    ])("shows its affixes inside %s select's box", (_, kind, value, box) => {
        controlled(value, (props) => (
            <SelectField
                component={{ ...base, options, prefix: 'Room', suffix: 'floor', ...kind } as Select}
                optionsUrl={url}
                {...props}
            />
        ));
        const control = document.querySelector(box)!;
        expect(control.contains(screen.getByText('Room'))).toBe(true);
        expect(control.contains(screen.getByText('floor'))).toBe(true);
    });

    it('moves a chosen option of a reorderable select, which writes the new order', () => {
        const onChange = renderSelect(['vi', 'en'], {
            ...reviewer,
            name: 'languages',
            options: [
                { value: 'vi', label: 'Vietnamese' },
                { value: 'en', label: 'English' },
            ],
            multiple: true,
            reorderable: true,
        });
        expect(screen.getByRole('button', { name: 'Move Vietnamese back' }).ariaDisabled).toBe('true');
        expect(screen.getByRole('button', { name: 'Reorder Vietnamese' })).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Move Vietnamese forward' }));
        expect(onChange).toHaveBeenLastCalledWith(['en', 'vi']);
    });

    it('keeps the order of a read-only multiple choice', () => {
        renderSelect(['vi', 'en'], {
            ...reviewer,
            options: [
                { value: 'vi', label: 'Vietnamese' },
                { value: 'en', label: 'English' },
            ],
            multiple: true,
            reorderable: true,
            readOnly: true,
        });
        expect(screen.getByRole('combobox')).toHaveProperty('readOnly', true);
        expect(screen.queryByRole('button', { name: /Move/ })).toBeNull();
    });

    it('stops offering to create related records at the selection limit', async () => {
        serveOptions([]);
        renderSelect(['1'], {
            ...reviewer,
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
        serveOptions([]);
        const relationship = { titleAttribute: 'name' };
        renderSelect(null, { ...reviewer, name: 'venue_id', label: 'Venue', relationship, createOptionForm: true });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Toong Hub' } });
        expect(await screen.findByRole('option', { name: 'Create “Toong Hub”' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: /record/ })).toBeNull();
        cleanup();
        renderSelect('3', { ...reviewer, name: 'venue_id', label: 'Venue', relationship, editOptionForm: true });
        const edit = screen.getByRole('button', { name: 'Edit the record chosen for Venue' });
        // Inside the field's boundary, before the chevron.
        const group = edit.closest('[data-slot=input-group]')!;
        expect(group.contains(screen.getByRole('combobox'))).toBe(true);
        const chevron = screen.getByRole('button', { name: 'Show options' });
        expect(edit.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        cleanup();
        renderSelect(null, { ...reviewer, name: 'venue_id', label: 'Venue', relationship });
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
            downloadUrls: {},
        };
        const request = vi.fn(async ({ url }: { url: string }) => ({
            data: JSON.stringify(url.endsWith('/option-form') ? tag : []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        renderSelect([], {
            ...reviewer,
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
        renderSelect('1', { ...reviewer, name: 'subcategory_id', label: 'Subcategory', options, nullable: true });
        const trigger = screen.getByRole('combobox');
        // The chevron stays the trigger's last part, at its end, and the clear sits just before it, where a searchable
        // select's input group puts its clear before its chevron button.
        expect(trigger.lastElementChild?.tagName.toLowerCase()).toBe('svg');
        expect(trigger.className).not.toMatch(/\bpe-14\b/);
        expect(screen.getByRole('button', { name: 'Clear' }).className).toContain('end-9');
        cleanup();
        renderSelect('1', {
            ...reviewer,
            name: 'category_id',
            label: 'Category',
            options,
            nullable: true,
            searchable: true,
        });
        const clear = screen.getByRole('button', { name: 'Clear' });
        const chevron = screen.getByRole('button', { name: 'Show options' });
        expect(clear.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(chevron.className).not.toContain('hidden');
    });

    it('shows a read-only choice as text, which the user may focus but not change', () => {
        const options = [{ value: '1', label: 'An Pham' }];
        renderSelect('1', { ...reviewer, name: 'user_id', label: 'Author', options, nullable: true, readOnly: true });
        const trigger = screen.getByRole('combobox');
        expect(trigger).toHaveProperty('disabled', false);
        expect(trigger.getAttribute('aria-readonly')).toBe('true');
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
        cleanup();
        serveOptions([]);
        renderSelect('1', {
            ...reviewer,
            name: 'user_id',
            label: 'Author',
            relationship: { titleAttribute: 'name' },
            readOnly: true,
            createOptionForm: true,
            editOptionForm: true,
        });
        const input = screen.getByRole('combobox');
        expect(input).toHaveProperty('disabled', false);
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('waits for the typing to pause as long as the field says before it searches', async () => {
        vi.useFakeTimers();
        const request = serveOptions([]);
        renderSelect(null, {
            ...reviewer,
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
        const request = serveOptions([{ value: 'France', label: 'France' }]);
        const onChange = renderSelect(null, {
            ...reviewer,
            name: 'shipping_country',
            searchable: true,
            searchResults: true,
        });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'fra' } });
        await vi.advanceTimersByTimeAsync(1000);
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                url: `${url}/fields/shipping_country/options`,
                params: { search: 'fra', page: 1 },
            }),
        );
        if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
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
        renderSelect(null, { ...reviewer, relationship: { titleAttribute: 'name', preload: true } });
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

describe('SelectField with options from another field', () => {
    const cities: Record<string, SelectOption[]> = {
        '1': [
            { value: '10', label: 'Paris' },
            { value: '11', label: 'Lyon' },
        ],
        '2': [{ value: '20', label: 'Berlin' }],
    };
    const component = { ...base, name: 'city_id', nullable: true, optionsFrom: 'country_id' };

    // `setParent` changes the country that the city select depends on.
    function dependent(initial: FormDataConvertible) {
        const request = vi.fn(async ({ params }: { params: { parent: string } }) => ({
            data: JSON.stringify(cities[params.parent] ?? []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parent: FormDataConvertible) => void = () => {};
        function City(props: Contract) {
            const [parent, setParent] = useState(initial);
            set = setParent;
            return <SelectField component={component} optionsUrl={url} parentValue={parent} {...props} />;
        }
        const { onChange } = controlled('10', (props) => <City {...props} />);
        const parents = () => request.mock.calls.map(([config]) => config.params.parent);
        return { onChange, parents, setParent: (parent: FormDataConvertible) => act(() => set(parent)) };
    }

    it("loads the parent's options and drops a choice that a new parent doesn't offer", async () => {
        const { onChange, parents, setParent } = dependent(1);
        const trigger = screen.getByRole('combobox');
        await waitFor(() => expect(trigger.textContent).toContain('Paris'));
        expect(parents()).toEqual(['1']);

        setParent(2);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual(['1', '2']);
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'Berlin' }));
        expect(onChange).toHaveBeenLastCalledWith('20');

        setParent(null);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual(['1', '2']);
    });

    it('waits for the parent to settle, and keeps a choice that its options include', async () => {
        const { onChange, parents, setParent } = dependent(1);
        await waitFor(() => expect(parents()).toEqual(['1']));
        setParent(2);
        setParent(1);
        await waitFor(() => expect(parents()).toEqual(['1', '1']));
        await waitFor(() => expect(screen.getByRole('combobox').textContent).toContain('Paris'));
        expect(onChange).not.toHaveBeenCalled();
    });

    it("loads a new parent's options once its changes pause, and only the last parent's", async () => {
        const { parents, setParent } = dependent(1);
        await waitFor(() => expect(parents()).toEqual(['1']));
        setParent(2);
        expect(parents(), 'the change waits for the pause').toEqual(['1']);
        setParent(1);
        setParent(2);
        await waitFor(() => expect(parents()).toEqual(['1', '2']));
        await waitFor(() => expect(screen.getByRole('combobox').textContent).not.toContain('Paris'));
    });

    it("offers none of the last parent's options once a new parent's fail to load", async () => {
        const request = vi.fn(async ({ params }: { params: { parent: string } }) => {
            if (params.parent === '2') throw new Error('offline');
            return { data: JSON.stringify(cities[params.parent]) };
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parent: FormDataConvertible) => void = () => {};
        function City(props: Contract) {
            const [parent, setParent] = useState<FormDataConvertible>(1);
            set = setParent;
            return <SelectField component={component} optionsUrl={url} parentValue={parent} {...props} />;
        }
        const { onChange } = controlled('10', (props) => <City {...props} />);
        const trigger = screen.getByRole('combobox');
        await waitFor(() => expect(trigger.textContent).toContain('Paris'));
        act(() => set(2));
        expect(await screen.findByRole('alert')).toBeTruthy();
        fireEvent.click(trigger);
        expect(screen.queryByRole('option', { name: 'Paris' })).toBeNull();
        expect(onChange).not.toHaveBeenCalled();
    });

    it('loads the options of several parents for all their values, and none while one has no value', async () => {
        const rooms = { ...base, name: 'room', nullable: true, optionsFrom: ['city_id', 'floor'] };
        const request = vi.fn(async ({ params }: { params: { parent: string[] } }) => ({
            data: JSON.stringify([{ value: params.parent.join('-'), label: `Room ${params.parent[1]}` }]),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parents: FormDataConvertible[]) => void = () => {};
        function Room(props: Contract) {
            const [parents, setParents] = useState<FormDataConvertible[]>([10, 2]);
            set = setParents;
            return <SelectField component={rooms} optionsUrl={url} parentValue={parents} {...props} />;
        }
        const { onChange } = controlled('10-2', (props) => <Room {...props} />);
        const parents = () => request.mock.calls.map(([config]) => config.params.parent);
        await waitFor(() => expect(screen.getByRole('combobox').textContent).toContain('Room 2'));
        expect(parents()).toEqual([['10', '2']]);

        act(() => set([10, null]));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual([['10', '2']]);

        act(() => set([10, 3]));
        await waitFor(() =>
            expect(parents()).toEqual([
                ['10', '2'],
                ['10', '3'],
            ]),
        );
    });
});

describe('SelectField that searches the options of another field', () => {
    const lead: Select = {
        name: 'lead_id',
        label: 'Lead',
        required: false,
        nullable: true,
        optionsFrom: 'lead_type',
        searchable: true,
        searchResults: true,
    };

    it('searches those of its value, and nothing while it has none', async () => {
        const request = vi.fn(async ({ params }: { params: { parent: string } }) => ({
            data: JSON.stringify([{ value: '3', label: `The ${params.parent}` }]),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parent: FormDataConvertible) => void = () => {};
        function Lead(props: Contract) {
            const [parent, setParent] = useState<FormDataConvertible>('post');
            set = setParent;
            return (
                <SelectField
                    component={lead}
                    optionsUrl={url}
                    parentValue={parent}
                    optionLabel="Rust 1.92"
                    {...props}
                />
            );
        }
        const { onChange } = controlled('7', (props) => <Lead {...props} />);
        expect(screen.getByRole('combobox')).toHaveProperty('value', 'Rust 1.92');
        expect(request, 'the search waits for the user').not.toHaveBeenCalled();

        act(() => set('meetup'));
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Th' } });
        await waitFor(() =>
            expect(request).toHaveBeenLastCalledWith(
                expect.objectContaining({ params: { parent: 'meetup', search: 'Th', page: 1 } }),
            ),
        );
        fireEvent.click(await screen.findByRole('option', { name: 'The meetup' }));
        expect(onChange).toHaveBeenLastCalledWith('3');

        act(() => set(null));
        expect(screen.getByRole('combobox')).toHaveProperty('disabled', true);
    });

    it('asks for the field that it depends on while that field is empty', () => {
        controlled(null, (props) => (
            <SelectField component={lead} optionsUrl={url} parentValue={null} parentLabel="Lead type" {...props} />
        ));
        const input = screen.getByRole('combobox');
        expect(input).toHaveProperty('disabled', true);
        expect(input.getAttribute('placeholder')).toBe('Choose Lead type first');
        expect(input.className, 'a narrow box shows that its placeholder goes on').toContain('text-ellipsis');
        cleanup();

        controlled(null, (props) => (
            <SelectField component={lead} optionsUrl={url} parentValue="post" parentLabel="Lead type" {...props} />
        ));
        expect(screen.getByRole('combobox').getAttribute('placeholder')).not.toBe('Choose Lead type first');
    });
});

describe('SelectField as a combobox', () => {
    it.each<[string, Partial<Select>]>([
        ['a select', { options }],
        ['a multiple select', { options, multiple: true }],
        ['a searchable select', { options, searchable: true }],
        ['a searchable multiple select', { options, searchable: true, multiple: true }],
        [
            'a select with option groups',
            { options, optionGroups: [{ label: 'Archive', options: [{ value: 'archived', label: 'Archived' }] }] },
        ],
    ])('builds %s', async (_, select) => {
        const component = { ...base, label: 'Status', ...select };
        controlled(component.multiple ? [] : null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        await checkCombobox();
    });

    it("builds a relationship select on the server's search", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = {
            ...base,
            name: 'tags',
            label: 'Tags',
            multiple: true,
            relationship: { titleAttribute: 'name' },
        };
        controlled([], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        await checkCombobox();
    });
});

describe('SelectField announcements', () => {
    afterEach(() => vi.mocked(usePage).mockRestore());

    it('says how many options a searchable select finds', async () => {
        vietnamese();
        const component = { ...base, label: 'Status', options, searchable: true };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'dra' } });
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'zz' } });
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it('names the chip that a multiple select removes', async () => {
        vietnamese();
        const component = { ...base, label: 'Status', options, searchable: true, multiple: true };
        controlled(['draft'], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Remove Draft' }));
        await waitFor(() => expect(announced()).toContain('Đã bỏ Draft'));
    });

    it("says what a relationship select's search on the server found", async () => {
        vietnamese();
        const request = vi.fn(async () => ({ data: JSON.stringify([]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = { ...base, name: 'venue_id', label: 'Venue', relationship: { titleAttribute: 'name' } };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Ha' } });
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({
                    params: expect.objectContaining({ search: 'Ha' }),
                }),
            ),
        );
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });
});

describe("a field's control takes the density's height", () => {
    it('as a plain, a searchable and a multiple select', () => {
        field('draft', (props) => (
            <SelectField component={{ ...base, options }} optionsUrl="/admin/posts" {...props} />
        ));
        expect(classes(screen.getByRole('combobox'))).toContain('data-[size=default]:h-8');
        cleanup();
        field(null, (props) => (
            <SelectField component={{ ...base, options, searchable: true }} optionsUrl="/admin/posts" {...props} />
        ));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="input-group"]'))).toContain('h-8');
        cleanup();
        field(['draft'], (props) => (
            <SelectField
                component={{ ...base, options, searchable: true, multiple: true }}
                optionsUrl="/admin/posts"
                {...props}
            />
        ));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-8']),
        );
    });
});

describe('a select of codes', () => {
    afterEach(() => vi.mocked(usePage).mockRestore());

    const countries = {
        ...base,
        searchable: true,
        optionsSource: { kind: 'country' as const, codes: ['DE', 'AT', 'VN'], preferred: ['VN'] },
    };
    const draw = (value: FormDataConvertible, component: Select) =>
        controlled(value, (props) => <SelectField component={component} optionsUrl={url} {...props} />).onChange;
    const names = () => screen.getAllByRole('option').map((option) => option.textContent);

    it("names the codes in the panel's language, with the preferred ones first", async () => {
        vietnamese();
        const onChange = draw('DE', countries);
        const input = screen.getByRole<HTMLInputElement>('combobox');
        expect(input.value).toBe('Đức');
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Áo' });
        expect(names()).toEqual(['Việt Nam', 'Áo', 'Đức']);
        expect(document.querySelectorAll('[data-slot="combobox-separator"]')).toHaveLength(1);
        fireEvent.click(screen.getByRole('option', { name: 'Việt Nam' }));
        expect(onChange).toHaveBeenLastCalledWith('VN');
    });

    it('finds a country by its code', async () => {
        draw(null, countries);
        const input = screen.getByRole('combobox');
        fireEvent.input(input, { target: { value: 'de' } });
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Germany' });
        expect(names()).toEqual(['Germany']);
    });

    it('names a value that it leaves out, and keeps it', async () => {
        const zones = {
            ...base,
            required: true,
            optionsSource: { kind: 'timeZone' as const, codes: ['Asia/Bangkok', 'Asia/Ho_Chi_Minh'] },
        };
        for (const searchable of [false, true]) {
            const onChange = draw('Asia/Saigon', { ...zones, searchable });
            const select = screen.getByRole<HTMLInputElement>('combobox');
            expect(searchable ? select.value : select.textContent).toContain('Asia/Saigon (GMT+7)');
            fireEvent.keyDown(select, { key: 'ArrowDown' });
            await screen.findByRole('option', { name: 'Asia/Ho Chi Minh (GMT+7)' });
            expect(names()).toEqual(['Asia/Bangkok (GMT+7)', 'Asia/Ho Chi Minh (GMT+7)']);
            fireEvent.keyDown(select, { key: 'Escape' });
            expect(onChange).not.toHaveBeenCalled();
            cleanup();
        }
    });

    it('tells apart two languages of one name, also a value that it leaves out', async () => {
        const languages = { ...base, optionsSource: { kind: 'language' as const, codes: ['ak', 'tw'] } };
        draw('tw', languages);
        const select = screen.getByRole('combobox');
        expect(select.textContent).toContain('Akan (tw)');
        fireEvent.keyDown(select, { key: 'ArrowDown' });
        await screen.findByRole('option', { name: 'Akan (ak)' });
        expect(names()).toEqual(['Akan (ak)', 'Akan (tw)']);
        cleanup();
        draw('tw', { ...languages, optionsSource: { kind: 'language', codes: ['ak', 'en'] } });
        expect(screen.getByRole('combobox').textContent).toContain('Akan (tw)');
    });

    it('names each of several languages', () => {
        const languages = {
            ...base,
            multiple: true,
            optionsSource: { kind: 'language' as const, codes: ['en', 'vi'] },
        };
        draw(['vi', 'pt-BR'], languages);
        expect(screen.getByRole('combobox').textContent).toContain('Vietnamese, Portuguese (Brazil)');
        cleanup();
        draw(['vi', 'pt-BR'], { ...languages, searchable: true });
        expect(screen.getByText('Portuguese (Brazil)')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Remove Vietnamese' })).toBeTruthy();
    });
});
