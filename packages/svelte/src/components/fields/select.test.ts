// @vitest-environment jsdom
import type { Select } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, it, vi } from 'vitest';
import { part } from '@/test/parts';
import { SelectField as BareSelectField } from '@/components/fields/select';
import { base, controlled, options, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

const SelectField = framed(BareSelectField);

afterEach(() => {
    cleanup();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

const url = '/admin/posts';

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
