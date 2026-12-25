// @vitest-environment jsdom
import type { Component, FormLocales, FormStore } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';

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

const Form = component((props: { record: Record<string, unknown> }) => {
    const { record } = props;
    const store = useFormStore(() => ({ components, operation: 'edit', record, locales }));
    form.store = store;
    return () => part(FormRenderer, { store, resourceUrl: '/admin/meetups' });
});

afterEach(cleanup);

describe('LocaleSwitcher', () => {
    it('shows each locale in turn and keeps what the user typed in the others', async () => {
        draw(() => part(Form, { record: { title: { en: 'Meetup', vi: 'Gặp mặt' } } }));
        const title = (await screen.findByLabelText(/Title/)) as HTMLInputElement;
        expect(title.value).toBe('Meetup');
        await fireEvent.input(title, 'Meetups');

        await fireEvent.click(await screen.findByRole('button', { name: 'Vietnamese' }));
        expect((screen.getByLabelText(/Title/) as HTMLInputElement).value).toBe('Gặp mặt');

        await fireEvent.click(screen.getByRole('button', { name: 'English, required' }));
        expect((screen.getByLabelText(/Title/) as HTMLInputElement).value).toBe('Meetups');
        expect(form.store?.getSnapshot().values.title).toEqual({ en: 'Meetups', vi: 'Gặp mặt' });
    });

    it('marks the locale that a required field needs, with what it lacks', async () => {
        draw(() => part(Form, { record: { title: {} } }));
        const english = await screen.findByRole('button', { name: /^English, required, / });
        expect(english.textContent).toContain('*');
        expect(screen.getByRole('button', { name: /^Vietnamese/ }).textContent).not.toContain('*');
    });

    it('marks a locale whose value has an error', async () => {
        draw(() => part(Form, { record: { title: { en: 'Meetup' } } }));
        await screen.findByLabelText(/Title/);
        await act(() => form.store?.setErrors({ 'title.vi': 'The title (Vietnamese) field is required.' }));
        expect(await screen.findByRole('button', { name: 'Vietnamese, with errors' })).toBeTruthy();
    });
});
