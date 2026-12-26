// @vitest-environment jsdom
import type { Component, FormLocales, FormStore } from '@halogenhq/core';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useLayoutEffect } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';

vi.mock('@/lib/toast', () => ({ toast: vi.fn() }));

const locales: FormLocales = {
    available: [
        { code: 'en', label: 'English' },
        { code: 'vi', label: 'Vietnamese' },
    ],
    active: 'en',
};

const components = [
    { component: 'TextInput', name: 'title', label: 'Title', required: true, translatable: true },
] as Component[];

const form: { store?: FormStore } = {};

function Form({ record }: { record: Record<string, unknown> }) {
    const store = useFormStore({ components, operation: 'edit', record, locales });
    useLayoutEffect(() => {
        form.store = store;
    });
    return <FormRenderer store={store} resourceUrl="/admin/meetups" />;
}

afterEach(cleanup);

describe('LocaleSwitcher', () => {
    it('shows each locale in turn and keeps what the user typed in the others', async () => {
        render(<Form record={{ title: { en: 'Meetup', vi: 'Gặp mặt' } }} />);
        const title = (await screen.findByLabelText(/Title/)) as HTMLInputElement;
        expect(title.value).toBe('Meetup');
        fireEvent.change(title, { target: { value: 'Meetups' } });

        fireEvent.click(await screen.findByRole('button', { name: 'Vietnamese' }));
        expect((screen.getByLabelText(/Title/) as HTMLInputElement).value).toBe('Gặp mặt');

        fireEvent.click(screen.getByRole('button', { name: 'English, required' }));
        expect((screen.getByLabelText(/Title/) as HTMLInputElement).value).toBe('Meetups');
        expect(form.store?.getSnapshot().values.title).toEqual({ en: 'Meetups', vi: 'Gặp mặt' });
    });

    it('marks the locale that a required field needs, with what it lacks', async () => {
        render(<Form record={{ title: {} }} />);
        const english = await screen.findByRole('button', { name: /^English, required, / });
        expect(english.textContent).toContain('*');
        expect(screen.getByRole('button', { name: /^Vietnamese/ }).textContent).not.toContain('*');
    });

    it('marks a locale whose value has an error', async () => {
        render(<Form record={{ title: { en: 'Meetup' } }} />);
        await screen.findByLabelText(/Title/);
        act(() => form.store?.setErrors({ 'title.vi': 'The title (Vietnamese) field is required.' }));
        expect(await screen.findByRole('button', { name: 'Vietnamese, with errors' })).toBeTruthy();
    });
});
