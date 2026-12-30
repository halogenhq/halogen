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

    it('clears its choice with the button between the value and the chevron', () => {
        const options = [{ value: '1', label: 'News' }];
        renderSelect('1', { ...reviewer, name: 'subcategory_id', label: 'Subcategory', options, nullable: true });
        const trigger = screen.getByRole('combobox');
        // The chevron stays the trigger's last part, at its end, and the clear sits just before it, where a searchable
        // select's input group puts its clear before its chevron button.
        expect(trigger.lastElementChild?.tagName.toLowerCase()).toBe('svg');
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
