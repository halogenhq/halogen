// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormRenderer } from '@/components/form-renderer';
import { Icon } from '@/components/icon';
import { useFormStore, type FormStore } from '@/lib/form-store';
import {
    registerHalogenComponent,
    registerHalogenIcon,
    registerHalogenPage,
    type CustomFieldProps,
} from '@/lib/registry';
import type { AnyComponent, ResourceRecord } from '@/types';

afterEach(cleanup);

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
registerHalogenComponent('PointPicker', PointPicker);

const picker = {
    component: 'PointPicker',
    custom: 'field',
    name: 'location',
    label: 'Location',
    required: false,
    helperText: 'Where it takes place.',
    props: { center: [21, 105] },
} as AnyComponent;

function renderForm(schema: AnyComponent[], record?: ResourceRecord) {
    const store: { current?: FormStore } = {};
    function Form() {
        store.current = useFormStore(schema, record ? 'edit' : 'create', record);
        return <FormRenderer store={store.current} resourceUrl="/admin/meetups" />;
    }
    render(<Form />);
    return store as { current: FormStore };
}

describe('the host registry', () => {
    it('renders a host field with its typed props, and writes its value to the form store', () => {
        const store = renderForm([picker]);
        const control = screen.getByLabelText('Location');
        expect(screen.getByText('Where it takes place.')).toBeTruthy();
        expect(store.current.values.location).toBeNull();

        fireEvent.click(control);
        expect(store.current.values.location).toEqual({ lat: 21, lng: 105 });
        expect(control.textContent).toBe('21,105');
    });

    it("starts a host field from the record's value", () => {
        renderForm([picker], { id: 1, location: { lat: 10, lng: 106 } } as ResourceRecord);
        expect(screen.getByLabelText('Location').textContent).toBe('10,106');
    });

    it('shows a component that no asset module registers as unknown', () => {
        renderForm([{ ...picker, component: 'Missing' } as AnyComponent]);
        expect(screen.getByRole('alert').textContent).toBe('Unknown component Missing');
    });

    it("refuses a built-in's name, Halogen's page namespace and a second registration", () => {
        expect(() => registerHalogenComponent('TextInput', PointPicker)).toThrow();
        expect(() => registerHalogenComponent('PointPicker', PointPicker)).toThrow();
        const page = () => Promise.resolve({ default: () => null });
        expect(() => registerHalogenPage('Halogen/Reports', page)).toThrow();
        registerHalogenPage('Reports', page);
        expect(() => registerHalogenPage('Reports', page)).toThrow();
    });

    it('draws a custom icon with what its asset module registers, and leaves an unregistered one empty', () => {
        registerHalogenIcon('forge-anvil', (props) => <svg data-testid="anvil" {...props} />);
        const { container } = render(
            <>
                <Icon name="custom:forge-anvil" className="size-4" />
                <Icon name="custom:missing" />
            </>,
        );
        expect(screen.getByTestId('anvil').getAttribute('class')).toBe('size-4');
        expect(container.querySelectorAll('svg')).toHaveLength(2);
        expect(() => registerHalogenIcon('forge-anvil', () => null)).toThrow();
    });
});
