// @vitest-environment jsdom
import { fireEvent, getByRole, queryByRole } from '@testing-library/dom';
import { afterEach, expect, it } from 'vitest';
import '../src/maps-entry.js';
import '../src/maps-picker.js';
import { placeOf } from '../src/place-map.js';
import { entryProps, hostForm, layout, pickerProps } from './fixtures';

const pin = (element: Element) => element.querySelector('.halogen-maps-pin');

function pick(values: Record<string, unknown>, { operation = 'edit', input = {} } = {}) {
    const form = hostForm(values, operation);
    const element = document.createElement('maps-picker') as HTMLElement & Record<string, unknown>;
    Object.assign(element, { props: pickerProps, component: layout(input), slotNames: ['child-0', 'child-1'], form });
    document.body.append(element);
    return { element, form };
}

afterEach(() => document.body.replaceChildren());

it.each([
    [21.0245, 105.8532, true],
    ['21.0245', '105.8532', true],
    [0, 0, true],
    [21, null, false],
    ['', '', false],
    [' ', 1, false],
    ['-', 1, false],
    [90.1, 0, false],
    [0, -180.5, false],
])('reads %j and %j as a place: %s', (latitude, longitude, isPlace) => {
    expect(placeOf(latitude, longitude) !== null).toBe(isPlace);
});

it('writes numbers to number inputs, and text to the others', () => {
    for (const [type, isNumber] of [
        ['number', true],
        [undefined, false],
    ] as const) {
        const values: Record<string, unknown> = { latitude: null, longitude: null };
        const { element } = pick(values, { input: { type } });
        expect(pin(element)).toBeNull();
        fireEvent.click(getByRole(element, 'button', { name: 'Put the pin at the center' }));
        expect(
            [values.latitude, values.longitude].every((one) => typeof one === (isNumber ? 'number' : 'string')),
        ).toBe(true);
        expect(Number(values.latitude)).toBeCloseTo(20, 4);
        expect(pin(element)).not.toBeNull();
    }
});

it('follows the inputs, and drops the pin with half a place', () => {
    const { element, form } = pick({ latitude: 21, longitude: 105 });
    expect(pin(element)).not.toBeNull();
    form.set('longitude', null);
    expect(pin(element)).toBeNull();
    form.set('longitude', 105.5);
    expect(pin(element)).not.toBeNull();
});

it.each([
    ['on a View page', { operation: 'view' }],
    ['with disabled inputs', { input: { disabled: true } }],
    ['with read-only inputs', { input: { readOnly: true } }],
])('takes no pin %s', (_, options) => {
    const { element } = pick({ latitude: 21, longitude: 105 }, options);
    expect(queryByRole(element, 'button', { name: 'Put the pin at the center' })).toBeNull();
    expect(getByRole(element, 'button', { name: 'Zoom in' })).not.toBeNull();
});

it('lets go of the form when it leaves the page, and draws again when it comes back', () => {
    const { element, form } = pick({ latitude: 21, longitude: 105 });
    element.remove();
    expect(form.listeners.size).toBe(0);
    document.body.append(element);
    expect(form.listeners.size).toBe(1);
    expect(element.querySelectorAll('.leaflet-pane.leaflet-map-pane')).toHaveLength(1);
});

it('says that the map is missing once no tile loads', () => {
    const { element } = pick({ latitude: 21, longitude: 105 });
    const status = getByRole(element, 'status');
    expect(status.textContent).toBe('');
    fireEvent.error(element.querySelector('img.leaflet-tile')!);
    expect(status.textContent).toBe("The map can't load.");
});

it('fills every placeholder of the link', () => {
    const element = document.createElement('maps-entry');
    Object.assign(element, { props: entryProps, value: { lat: 1.5, lng: -2 } });
    document.body.append(element);
    expect(getByRole(element, 'link', { name: '1.5, -2' }).getAttribute('href')).toBe(
        'https://maps.example.com/?q=1.5,-2&at=1.5',
    );
});
