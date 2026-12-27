// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { entryProps, hostForm, layout, pickerProps } from './fixtures';

/*
 * The Maps plugin's custom elements against the element contract, hosted as every renderer hosts them, with no renderer.
 */

const entry = { component: 'MapsEntry', custom: 'entry', name: 'place', label: 'Location' } as never;

const picker = (values: Record<string, unknown>, operation = 'edit', input = {}) => ({
    props: pickerProps,
    component: layout(input),
    slotNames: ['child-0', 'child-1'],
    form: hostForm(values, operation) as never,
});

runPluginElements({
    load: () => import('../src/maps.js'),
    cases: [
        {
            name: 'a picker with a place',
            kind: 'layout',
            component: 'MapsPicker',
            props: picker({ latitude: 21.0245, longitude: 105.8532 }),
            children: ['Latitude', 'Longitude'],
            expect: [
                { role: 'region', name: 'Map: click to place the pin' },
                { role: 'button', name: 'Zoom in' },
                { role: 'button', name: 'Move left' },
                { role: 'button', name: 'Put the pin at the center' },
            ],
        },
        {
            name: 'a picker without a place',
            kind: 'layout',
            component: 'MapsPicker',
            props: picker({ latitude: null, longitude: null }),
            children: ['Latitude', 'Longitude'],
        },
        {
            name: 'a picker that the user may not change',
            kind: 'layout',
            component: 'MapsPicker',
            props: picker({ latitude: 21.0245, longitude: 105.8532 }, 'edit', { disabled: true }),
            children: ['Latitude', 'Longitude'],
            expect: [{ role: 'region', name: 'Map' }],
        },
        {
            name: "a record's place",
            kind: 'entry',
            component: 'MapsEntry',
            props: { component: entry, props: entryProps, value: { lat: 21.0245, lng: 105.8532 } },
            expect: [
                { role: 'region', name: 'Map' },
                { role: 'link', name: '21.0245, 105.8532' },
            ],
        },
        {
            name: 'a record without a place',
            kind: 'entry',
            component: 'MapsEntry',
            props: { component: entry, props: entryProps, value: null },
            expect: [{ text: 'No location' }],
        },
    ],
});
