// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormRenderer } from '@/components/form-renderer';
import { resolveForm, UNSETTLED, useFormStore, type FormStore } from '@/lib/form-store';
import type { AnyComponent, ResourceRecord } from '@/types';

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
function renderForm(record?: ResourceRecord, schema: AnyComponent[] = components) {
    const store: { current?: FormStore } = {};
    function Form() {
        store.current = useFormStore(schema, record ? 'edit' : 'create', record);
        return <FormRenderer store={store.current} resourceUrl="/admin/posts" />;
    }
    render(<Form />);
    return store as { current: FormStore };
}

describe('FormRenderer', () => {
    it('shows and requires a field while its condition holds, from the store alone', () => {
        const store = renderForm();
        const publishedAt = screen.getByLabelText('Published at');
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

    it('submits nothing for a hidden field that was filled', () => {
        const store = renderForm();
        fireEvent.click(screen.getByRole('switch'));
        fireEvent.change(screen.getByLabelText('Published at'), { target: { value: '2026-12-02T10:30:15' } });
        fireEvent.click(screen.getByRole('switch'));
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Hello' } });
        const { values } = resolveForm(store.current.fields, store.current.values);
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
        expect(document.getElementById('code-error')?.textContent).toBe(UNSETTLED);
    });

    it("shows an entry's value from the record, which the form never submits", () => {
        const schema = [
            ...components,
            { component: 'TextEntry', name: 'word_count', label: 'Words', hiddenOn: ['create'] },
        ] as AnyComponent[];
        const store = renderForm({ title: 'Hello', published: false, published_at: null, word_count: 3 }, schema);
        expect(screen.getByRole('group', { name: 'Words' }).textContent).toContain('3');
        expect(store.current.values).not.toHaveProperty('word_count');
        cleanup();
        renderForm(undefined, schema);
        expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
    });
});
