// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, renderHook, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormContext } from '@/hooks/use-form-context';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { PanelProvider } from '@/lib/panel-context';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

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
const drawn = vi.fn();

function CityNote() {
    const form = useFormContext()!;
    const city = useFormSelector(form, ({ values }) => values.city);
    drawn(city);
    return (
        <button type="button" onClick={() => form.set('postcode', '00000')}>
            {String(city)}
        </button>
    );
}
registerHalogenComponent('CityNote', async () => ({ default: CityNote }));

function Form() {
    const store = useFormStore({ components: schema, operation: 'edit', record });
    return <FormRenderer store={store} resourceUrl="/admin/shops" />;
}

afterEach(cleanup);

describe('useFormContext', () => {
    it('reads and writes the form around a component, which draws again for what it reads alone', async () => {
        vi.mocked(usePage).mockReturnValue({
            url: '/admin/shops/1/edit',
            props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
        } as unknown as ReturnType<typeof usePage>);
        render(<Form />, { wrapper: PanelProvider });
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
        expect(renderHook(useFormContext).result.current).toBeUndefined();
    });
});
