// @vitest-environment jsdom
import type { Component, CustomFieldProps, FormStore, ResourceRecord } from '@halogenhq/core';
import { registerHalogenComponent, registerHalogenIcon } from '@halogenhq/core/registry';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useLayoutEffect } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { HostComponent } from '@/components/host-component';
import { Icon } from '@/components/icon';
import { useFormStore } from '@/hooks/use-form-store';
import { opened } from '@/test/form';
import { loadHostComponent } from '@/lib/registry';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

type Point = { lat: number; lng: number };

function PointPicker({ component, value, onChange, id }: CustomFieldProps<{ center: [number, number] }>) {
    const point = value as Point | null;
    return (
        <button
            id={id}
            type="button"
            onClick={() => onChange({ lat: component.props.center[0], lng: component.props.center[1] })}
        >
            {point ? `${point.lat},${point.lng}` : 'Pick'}
        </button>
    );
}
registerHalogenComponent('PointPicker', () => Promise.resolve({ default: PointPicker }));

const picker = {
    component: 'PointPicker',
    custom: 'field',
    name: 'location',
    label: 'Location',
    required: false,
    helperText: 'Where it takes place.',
    props: { center: [21, 105] },
} as Component;

function renderForm(schema: Component[], record?: ResourceRecord) {
    const latest: { current?: FormStore } = {};
    function Form() {
        const store = useFormStore({ components: schema, operation: record ? 'edit' : 'create', record });
        useLayoutEffect(() => {
            latest.current = store;
        });
        return <FormRenderer store={store} resourceUrl="/admin/meetups" />;
    }
    render(<Form />);
    return opened(latest.current!);
}

describe('the host registry', () => {
    it('renders a host field by its loader with its typed props, and writes its value to the form store', async () => {
        const store = renderForm([picker]);
        const control = await screen.findByLabelText('Location');
        expect(screen.getByText('Where it takes place.')).toBeTruthy();
        expect(store.current.values.location).toBeNull();

        fireEvent.click(control);
        expect(store.current.values.location).toEqual({ lat: 21, lng: 105 });
        expect(control.textContent).toBe('21,105');
    });

    it("starts a host field from the record's value", async () => {
        renderForm([picker], { id: 1, location: { lat: 10, lng: 106 } } as ResourceRecord);
        expect((await screen.findByLabelText('Location')).textContent).toBe('10,106');
    });

    it('shows a component that no asset module registers as unknown, and says why', () => {
        renderForm([{ ...picker, component: 'Missing' } as Component]);
        expect(screen.getByRole('alert').textContent).toBe(
            'Unknown component MissingNo asset module registers Missing, since the panel loads none.',
        );
    });

    it('shows a component whose code fails to load as unknown, and keeps the rest of the form', async () => {
        vi.spyOn(console, 'error').mockImplementation(() => {});
        registerHalogenComponent('BrokenPicker', () => Promise.reject(new Error('404')));
        renderForm([{ ...picker, name: 'venue', component: 'BrokenPicker' } as Component, picker]);

        expect((await screen.findByRole('alert')).textContent).toContain(
            'The code of BrokenPicker failed to load. Reload the page to try again.',
        );
        expect(screen.getByLabelText('Location')).toBeTruthy();
    });

    it('renders a component whose code has loaded in the first commit, with no fallback (UX-051)', async () => {
        registerHalogenComponent('ReadingTime', () =>
            Promise.resolve({ default: ({ minutes }: { minutes: number }) => <p>{minutes} min read</p> }),
        );
        await loadHostComponent('ReadingTime');
        render(<HostComponent name="ReadingTime" props={{ minutes: 6 }} fallback={<p>Loading</p>} />);
        expect(screen.queryByText('Loading')).toBeNull();
        expect(screen.getByText('6 min read')).toBeTruthy();
    });

    it('draws a custom icon from the node that its asset module registers, and leaves an unregistered one empty', () => {
        registerHalogenIcon('forge-anvil', [['path', { d: 'M4.5 7.5h15v3h-15z', fill: 'currentColor' }]]);
        const { container } = render(
            <>
                <Icon name="custom:forge-anvil" className="size-4" />
                <Icon name="custom:missing" />
            </>,
        );
        const [anvil, missing] = container.querySelectorAll('svg');
        expect(anvil.getAttribute('aria-hidden')).toBe('true');
        expect(anvil.classList.contains('size-4')).toBe(true);
        expect(anvil.getAttribute('viewBox')).toBe('0 0 24 24');
        expect(anvil.querySelector('path')?.getAttribute('d')).toBe('M4.5 7.5h15v3h-15z');
        expect(missing.childElementCount).toBe(0);
    });
});
