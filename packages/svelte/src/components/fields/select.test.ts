// @vitest-environment jsdom
import type { FieldBase, Select } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import { SelectField as BareSelectField } from '@/components/fields/select';
import { base, classes, controlled, field, options, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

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
    return controlled(initial, (props) => part(SelectField, { component, optionsUrl: url, ...props }), {
        id: component.name,
    }).onChange;
}

describe('SelectField', () => {
    it("draws a plain and a searchable select's clear at one size, and every select's text at the inputs' size on a phone", () => {
        const look = (component: Select) => {
            controlled('draft', (props) => part(SelectField, { component, optionsUrl: url, ...props }));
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
        controlled(['draft'], (props) =>
            part(SelectField, { component: { ...base, options, multiple: true } as Select, optionsUrl: url, ...props }),
        );
        expect(screen.getByRole('combobox').className.split(' ')).toContain('max-md:text-base');
    });

    it('writes booleans from a boolean select', async () => {
        const component = { ...base, boolean: true };
        const { onChange } = controlled(true, (props) => part(SelectField, { component, optionsUrl: url, ...props }));
        const trigger = screen.getByRole('combobox');
        expect(trigger.textContent).toContain('Yes');
        await fireEvent.click(trigger);
        await fireEvent.click(await screen.findByRole('option', { name: 'No' }));
        expect(onChange).toHaveBeenLastCalledWith(false);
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
        await fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        const ann = await screen.findByRole('option', { name: /Ann/ });
        expect(ann.textContent).toContain('Section editor');
        expect(ann.querySelector('img')?.getAttribute('src')).toBe('/storage/ann.png');
        expect(screen.getByRole('option', { name: /Bao/ }).querySelector('svg')).toBeTruthy();
    });

    it("keeps a picture's place on the options without one, in a list that has one", async () => {
        const people = [
            { value: '1', label: 'Ann', image: '/storage/ann.png' },
            { value: '2', label: 'Bao' },
        ];
        const place = async (options: typeof people) => {
            renderSelect(null, { ...reviewer, options, searchable: true });
            await fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
            const bao = await screen.findByRole('option', { name: 'Bao' });
            const found = bao.querySelector('.size-6');
            cleanup();
            return found;
        };
        expect(await place(people)).toBeTruthy();
        expect(await place(people.slice(1))).toBeNull();
    });

    it('says that a list without a search has no options', async () => {
        renderSelect(null, { ...reviewer, options: [], emptyMessage: 'No reviewers yet.' });
        await fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        const option = await screen.findByRole('option', { name: 'No reviewers yet.' });
        expect(option.getAttribute('aria-disabled')).toBe('true');
    });

    it.each([
        ['a plain', {}, null, '[data-slot=select-trigger]'],
        ['a searchable', { searchable: true }, null, '[data-slot=input-group]'],
        ['a multiple', { multiple: true, searchable: true }, ['draft'], '[data-slot=combobox-chips]'],
    ])("shows its affixes inside %s select's box", (_, kind, value, box) => {
        controlled(value, (props) =>
            part(SelectField, {
                component: { ...base, options, prefix: 'Room', suffix: 'floor', ...kind } as Select,
                optionsUrl: url,
                ...props,
            }),
        );
        const control = document.querySelector(box)!;
        expect(control.contains(screen.getByText('Room'))).toBe(true);
        expect(control.contains(screen.getByText('floor'))).toBe(true);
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
        controlled(component.multiple ? [] : null, (props) =>
            part(SelectField, { component, optionsUrl: url, ...props }),
        );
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
        controlled([], (props) => part(SelectField, { component, optionsUrl: url, ...props }));
        await checkCombobox();
    });
});

describe("a field's control takes the density's height", () => {
    it('as a plain, a searchable and a multiple select', () => {
        field('draft', (props) =>
            part(SelectField, { component: { ...base, options }, optionsUrl: '/admin/posts', ...props }),
        );
        expect(classes(screen.getByRole('combobox'))).toContain('data-[size=default]:h-8');
        cleanup();
        field(null, (props) =>
            part(SelectField, {
                component: { ...base, options, searchable: true },
                optionsUrl: '/admin/posts',
                ...props,
            }),
        );
        expect(classes(screen.getByRole('combobox').closest('[data-slot="input-group"]'))).toContain('h-8');
        cleanup();
        field(['draft'], (props) =>
            part(SelectField, {
                component: { ...base, options, searchable: true, multiple: true },
                optionsUrl: '/admin/posts',
                ...props,
            }),
        );
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-8']),
        );
    });
});
