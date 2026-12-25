// @vitest-environment jsdom
import type { Component, HostForm } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormContext } from '@/lib/use-form-context';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { cleanup, render } from '@/test/draw';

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

const CityNote = defineComponent(
    () => {
        const form = useFormContext()!;
        const city = useFormSelector(form, ({ values }) => values.city);
        return () => {
            drawn(city.value);
            return h('button', { type: 'button', onClick: () => form.set('postcode', '00000') }, String(city.value));
        };
    },
    { inheritAttrs: false },
);
registerHalogenComponent('CityNote', async () => ({ default: CityNote }));

const Form = defineComponent(() => {
    const store = useFormStore(() => ({ components: schema, operation: 'edit', record }));
    return () => h(FormRenderer, { store, resourceUrl: '/admin/shops' });
});

afterEach(cleanup);

describe('useFormContext', () => {
    it('reads and writes the form around a component, which draws again for what it reads alone', async () => {
        await render(() => h(Form));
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
        let form: HostForm | undefined | null = null;
        await render(() =>
            h(
                defineComponent(() => {
                    form = useFormContext();
                    return () => null;
                }),
            ),
        );
        expect(form).toBeUndefined();
    });
});
