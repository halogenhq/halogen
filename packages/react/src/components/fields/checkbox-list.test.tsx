// @vitest-environment jsdom
import { http } from '@inertiajs/react';
import { act, cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { CheckboxListField } from '@/components/fields/checkbox-list';
import { base, controlled, options } from '@/test/fields';

afterEach(cleanup);

describe('CheckboxListField', () => {
    const list = { ...base, name: 'tags', options, bulkToggleable: true };

    afterEach(() => vi.restoreAllMocks());

    it('checks the values and writes the list of the checked options', () => {
        const { onChange } = controlled(['draft'], (props) => (
            <CheckboxListField component={list} optionsUrl="/admin/posts" {...props} />
        ));
        const [draft, published] = screen.getAllByRole('checkbox');
        expect(draft.getAttribute('aria-checked')).toBe('true');
        expect(screen.getByRole('checkbox', { name: 'Draft' })).toBe(draft);
        expect(document.getElementById('title')).not.toBeNull();
        fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        fireEvent.click(draft);
        expect(onChange).toHaveBeenLastCalledWith(['published']);
    });

    it('checks or unchecks every option at once, keeping a value that no option shows', () => {
        const { onChange } = controlled(['hidden', 'draft'], (props) => (
            <CheckboxListField component={list} optionsUrl="/admin/posts" {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Select all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden', 'draft', 'published']);
        fireEvent.click(screen.getByRole('button', { name: 'Deselect all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden']);
    });

    it('describes its options, filters them by a search, and keeps a disabled or an extra one unchecked', () => {
        const component = {
            ...base,
            name: 'audiences',
            options: [...options, { value: 'archived', label: 'Archived' }],
            searchable: true,
            descriptions: { published: 'Readers can see it.' },
            disabledOptions: ['archived'],
            maxItems: 2,
        };
        const { onChange } = controlled(['draft'], (props) => (
            <CheckboxListField component={component} optionsUrl="/admin/posts" {...props} />
        ));
        const published = screen.getByRole('checkbox', { name: 'Published' });
        expect(document.getElementById(published.getAttribute('aria-describedby') ?? '')?.textContent).toBe(
            'Readers can see it.',
        );
        expect(screen.getByRole('checkbox', { name: 'Archived' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        fireEvent.change(screen.getByRole('searchbox', { name: 'Search Title' }), { target: { value: 'pub' } });
        expect(screen.getAllByRole('checkbox').map((checkbox) => checkbox.getAttribute('aria-checked'))).toEqual([
            'true',
        ]);
        fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'zzz' } });
        expect(screen.getByRole('status').textContent).toBe('No options match.');
    });

    it("loads a relationship's records from the field-options endpoint", async () => {
        const request = vi.fn(async ({ url }: { url: string }) => ({
            data: JSON.stringify(url.endsWith('/fields/tags/options') ? options : []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const related = { ...base, name: 'tags', relationship: { titleAttribute: 'name' } };
        const { onChange } = controlled([], (props) => (
            <CheckboxListField component={related} optionsUrl="/admin/posts" {...props} />
        ));
        fireEvent.click(await screen.findByRole('checkbox', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['published']);
        expect(request).toHaveBeenCalledTimes(1);
    });

    it("loads a relationship's records only once the save in flight has finished", async () => {
        const visit = (name: 'start' | 'finish') =>
            document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'post' } } }));
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const related = { ...base, name: 'tags', relationship: { titleAttribute: 'name' } };
        visit('start');
        controlled([], (props) => <CheckboxListField component={related} optionsUrl="/admin/posts" {...props} />);
        await act(() => Promise.resolve());
        expect(request).not.toHaveBeenCalled();
        visit('finish');
        expect(await screen.findByRole('checkbox', { name: 'Published' })).toBeTruthy();
        expect(request).toHaveBeenCalledTimes(1);
    });
});
