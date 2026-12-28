// @vitest-environment jsdom
import { fireEvent, getByRole } from '@testing-library/dom';
import { afterEach, expect, it, vi } from 'vitest';
import '../src/maps-entry.js';
import '../src/maps-picker.js';
import { placeOf } from '../src/place-map.js';
import { entryProps, hostForm, layout, pickerProps, scrollToMaps } from './fixtures';

const map = (element: Element) => element.querySelector<HTMLElement>('.leaflet-container')!;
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
        fireEvent.keyDown(map(element), { key: 'Enter' });
        expect(
            [values.latitude, values.longitude].every((one) => typeof one === (isNumber ? 'number' : 'string')),
        ).toBe(true);
        expect(Number(values.latitude)).toBeCloseTo(20, 4);
        expect(pin(element)).not.toBeNull();
        expect(element.querySelector(':scope > [role=status]')!.textContent).toBe(
            `Location: ${values.latitude}, ${values.longitude}`,
        );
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
    const values = { latitude: 21, longitude: 105 };
    const { element } = pick(values, options);
    fireEvent.click(getByRole(element, 'button', { name: 'Zoom out' }));
    fireEvent.click(map(element), { clientX: 40, clientY: 40 });
    fireEvent.keyDown(map(element), { key: 'Enter' });
    expect(values).toEqual({ latitude: 21, longitude: 105 });
    expect(map(element).hasAttribute('aria-describedby')).toBe(false);
});

it('lets go of the form when it leaves the page, and draws again when it comes back', () => {
    const { element, form } = pick({ latitude: 21, longitude: 105 });
    element.remove();
    expect(form.listeners.size).toBe(0);
    document.body.append(element);
    expect(form.listeners.size).toBe(1);
    expect(element.querySelectorAll('.leaflet-pane.leaflet-map-pane')).toHaveLength(1);
});

it('leaves nothing behind when it draws again', () => {
    const { element, form } = pick({ latitude: 21, longitude: 105 });
    element.component = layout({ readOnly: true });
    expect(map(element).classList).not.toContain('halogen-maps-picks');
    const set = vi.spyOn(form, 'set');
    fireEvent.keyDown(map(element), { key: 'Enter' });
    expect(set).not.toHaveBeenCalled();
    element.component = layout();
    fireEvent.keyDown(map(element), { key: 'Enter' });
    expect(set.mock.calls.map(([name]) => name)).toEqual(['latitude', 'longitude']);
});

it('says how the keyboard places the pin', () => {
    const { element } = pick({ latitude: null, longitude: null });
    const description = document.getElementById(map(element).getAttribute('aria-describedby')!);
    expect(description?.textContent).toBe('Enter places the pin in the middle.');
});

it('leaves Enter on a button to the button', () => {
    const { element } = pick({ latitude: null, longitude: null });
    fireEvent.keyDown(getByRole(element, 'button', { name: 'Zoom in' }), { key: 'Enter' });
    expect(pin(element)).toBeNull();
});

it('asks for no tile until the map is on the screen', () => {
    const { element } = pick({ latitude: 21, longitude: 105 });
    expect(element.querySelector('img.leaflet-tile')).toBeNull();
    scrollToMaps();
    expect(element.querySelector('img.leaflet-tile')).not.toBeNull();
    expect(getByRole(element, 'link', { name: 'Example' }).getAttribute('target')).toBe('_blank');
});

it('says that the map is missing once no tile loads', () => {
    const { element } = pick({ latitude: 21, longitude: 105 });
    scrollToMaps();
    const status = getByRole(map(element), 'status');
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
