// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const schema = [{ component: 'TextInput', name: 'title', label: 'Title', required: false }] as Component[];

function Form() {
    const [renders, setRenders] = useState(0);
    // An endpoint written inline, as the pages write theirs, is new on every render.
    const store = useFormStore({
        components: schema,
        operation: 'create',
        endpoint: { method: 'post', url: '/admin/posts' },
    });
    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                store.submit('post', '/admin/posts');
            }}
        >
            <FormRenderer store={store} resourceUrl="/admin/posts" />
            <button type="button" onClick={() => setRenders(renders + 1)}>
                Render again
            </button>
            <button type="submit">Save</button>
        </form>
    );
}

describe('useFormStore', () => {
    it("draws the session's values, keeps them across renders and saves them", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(<Form />);
        fireEvent.change(await screen.findByLabelText('Title'), { target: { value: 'Lifetimes' } });
        fireEvent.click(screen.getByRole('button', { name: 'Render again' }));
        expect(screen.getByLabelText<HTMLInputElement>('Title').value).toBe('Lifetimes');
        fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        expect(post).toHaveBeenCalledWith('/admin/posts', { title: 'Lifetimes' }, expect.any(Object));
    });
});
