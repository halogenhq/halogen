// @vitest-environment jsdom
import { http } from '@inertiajs/svelte';
import { screen, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import CheckboxListField from '@/components/fields/checkbox-list.svelte';
import { base, controlled, options } from '@/test/fields';

afterEach(cleanup);

describe('CheckboxListField', () => {
    const list = { ...base, name: 'tags', options, bulkToggleable: true };

    afterEach(() => vi.restoreAllMocks());

    it('checks the values and writes the list of the checked options', async () => {
        const { onChange } = controlled(['draft'], (props) =>
            part(CheckboxListField, { component: list, optionsUrl: '/admin/posts', ...props }),
        );
        const [draft, published] = screen.getAllByRole('checkbox');
        expect(draft.getAttribute('aria-checked')).toBe('true');
        expect(screen.getByRole('checkbox', { name: 'Draft' })).toBe(draft);
        expect(document.getElementById('title')).not.toBeNull();
        await fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        await fireEvent.click(draft);
        expect(onChange).toHaveBeenLastCalledWith(['published']);
    });

    it('checks or unchecks every option at once, keeping a value that no option shows', async () => {
        const { onChange } = controlled(['hidden', 'draft'], (props) =>
            part(CheckboxListField, { component: list, optionsUrl: '/admin/posts', ...props }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Select all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden', 'draft', 'published']);
        await fireEvent.click(screen.getByRole('button', { name: 'Deselect all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden']);
    });

    it('describes its options, filters them by a search, and keeps a disabled or an extra one unchecked', async () => {
        const component = {
            ...base,
            name: 'audiences',
            options: [...options, { value: 'archived', label: 'Archived' }],
            searchable: true,
            descriptions: { published: 'Readers can see it.' },
            disabledOptions: ['archived'],
            maxItems: 2,
        };
        const { onChange } = controlled(['draft'], (props) =>
            part(CheckboxListField, { component, optionsUrl: '/admin/posts', ...props }),
        );
        const published = screen.getByRole('checkbox', { name: 'Published' });
        expect(document.getElementById(published.getAttribute('aria-describedby') ?? '')?.textContent).toBe(
            'Readers can see it.',
        );
        const archived = screen.getByRole('checkbox', { name: 'Archived' });
        expect(archived.getAttribute('aria-disabled')).toBe('true');
        const isRow = (checkbox: HTMLElement) =>
            checkbox.closest('[data-slot="field"]')!.classList.contains('choice-row');
        expect([isRow(published), isRow(archived)], 'a label alone takes the whole row').toEqual([false, true]);
        await fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        await fireEvent.input(screen.getByRole('searchbox', { name: 'Search Title' }), 'pub');
        expect(screen.getAllByRole('checkbox').map((checkbox) => checkbox.getAttribute('aria-checked'))).toEqual([
            'true',
        ]);
        await fireEvent.input(screen.getByRole('searchbox'), 'zzz');
        expect(screen.getByRole('status').textContent).toBe('No options match');
    });

    it("loads a relationship's records from the field-options endpoint", async () => {
        const request = vi.fn(async ({ url }: { url: string }) => ({
            data: JSON.stringify(url.endsWith('/fields/tags/options') ? options : []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const related = { ...base, name: 'tags', relationship: { titleAttribute: 'name' } };
        const { onChange } = controlled([], (props) =>
            part(CheckboxListField, { component: related, optionsUrl: '/admin/posts', ...props }),
        );
        await fireEvent.click(await screen.findByRole('checkbox', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['published']);
        expect(request).toHaveBeenCalledTimes(1);
    });

    it('shows each group under its heading, and keeps a disabled option as the record holds it', async () => {
        const component = {
            ...base,
            name: 'channels',
            options: [{ value: 'web', label: 'Website' }],
            optionGroups: [
                { label: 'Email', options: [{ value: 'newsletter', label: 'Newsletter' }] },
                { label: 'Paper', options: [{ value: 'print', label: 'Print' }] },
            ],
            disabledOptions: ['print'],
            bulkToggleable: true,
            searchable: true,
        };
        const { onChange } = controlled(['print'], (props) =>
            part(CheckboxListField, { component, optionsUrl: '/admin/posts', ...props }),
        );
        const paper = screen.getByRole('group', { name: 'Paper' });
        const print = within(paper).getByRole('checkbox', { name: 'Print' });
        expect(print.getAttribute('aria-checked')).toBe('true');
        expect(print.getAttribute('aria-disabled')).toBe('true');
        expect(
            within(screen.getByRole('group', { name: 'Email' }))
                .getByRole('checkbox')
                .getAttribute('aria-checked'),
        ).toBe('false');
        await fireEvent.click(screen.getByRole('button', { name: 'Select all' }));
        expect(onChange).toHaveBeenLastCalledWith(['print', 'web', 'newsletter']);
        await fireEvent.click(screen.getByRole('button', { name: 'Deselect all' }));
        expect(onChange).toHaveBeenLastCalledWith(['print']);
        await fireEvent.input(screen.getByRole('searchbox'), 'news');
        expect(screen.queryByRole('group', { name: 'Paper' })).toBeNull();
        expect(screen.getAllByRole('checkbox')).toHaveLength(1);
    });

    it("loads a related value's options for the record, with their groups, descriptions and disabled ones", async () => {
        const answer = {
            optionGroups: [
                {
                    label: 'Posts',
                    options: [
                        { value: 'PostPolicy::update', label: 'Edit', description: 'PostPolicy::update' },
                        { value: 'PostPolicy::delete', label: 'Delete', description: 'PostPolicy::delete' },
                    ],
                },
            ],
            disabledOptions: ['PostPolicy::delete'],
        };
        const request = vi.fn<(config: { url: string; params?: unknown }) => Promise<{ data: string }>>(async () => ({
            data: JSON.stringify(answer),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const permissions = { ...base, name: 'permissions', recordOptions: true };
        const { onChange } = controlled([], (props) =>
            part(CheckboxListField, { component: permissions, optionsUrl: '/admin/roles', recordKey: '7', ...props }),
        );
        const posts = await screen.findByRole('group', { name: 'Posts' });
        const edit = within(posts).getByRole('checkbox', { name: 'Edit' });
        expect(document.getElementById(edit.getAttribute('aria-describedby') ?? '')?.textContent).toBe(
            'PostPolicy::update',
        );
        expect(within(posts).getByRole('checkbox', { name: 'Delete' }).getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(edit);
        expect(onChange).toHaveBeenLastCalledWith(['PostPolicy::update']);
        expect(request).toHaveBeenCalledTimes(1);
        expect(request.mock.calls[0][0]).toEqual(
            expect.objectContaining({ url: '/admin/roles/fields/permissions/options', params: { record: '7' } }),
        );
    });
});
