// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';
import CityNote, { drawn } from '@/test/city-note.svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { component, part } from '@/test/parts';

const schema = [
    {
        component: 'CityNote',
        custom: 'field',
        props: null,
        name: 'note',
        label: 'Note',
        required: false,
    },
    { component: 'TextInput', name: 'city', label: 'City' },
    { component: 'TextInput', name: 'postcode', label: 'Postcode' },
] as Component[];
const record = { id: 1, note: null, city: 'Berlin', postcode: '10115' };

registerHalogenComponent('CityNote', async () => ({ default: CityNote }));

const Form = component(() => {
    const store = useFormStore(() => ({ components: schema, operation: 'edit', record }));
    return () => part(FormRenderer, { store, resourceUrl: '/admin/shops' });
});

afterEach(cleanup);

describe('useFormContext', () => {
    it('reads and writes the form around a component, which draws again for what it reads alone', async () => {
        await render(() => part(Form));
        const button = await screen.findByRole('button', { name: 'Berlin' });
        expect(drawn).toHaveBeenCalledExactlyOnceWith('Berlin');

        await fireEvent.input(screen.getByLabelText('Postcode'), { target: { value: '20095' } });
        expect(drawn, 'another field draws nothing again').toHaveBeenCalledOnce();

        await fireEvent.input(screen.getByLabelText('City'), { target: { value: 'Hamburg' } });
        await waitFor(() => expect(button.textContent).toBe('Hamburg'));
        expect(drawn).toHaveBeenCalledTimes(2);

        await fireEvent.click(button);
        await waitFor(() => expect(screen.getByLabelText<HTMLInputElement>('Postcode').value).toBe('00000'));
    });

    it('is undefined outside a form', async () => {
        await render(() => part(CityNote));
        expect(screen.getByRole('button', { name: 'undefined' })).toBeTruthy();
    });
});
