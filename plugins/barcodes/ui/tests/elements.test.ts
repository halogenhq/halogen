// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { labels, scan } from './fixtures';

/*
 * The Barcodes plugin's custom elements against the element contract, hosted as every renderer hosts them, with no
 * renderer.
 */

const entry = { component: 'BarcodesImage', custom: 'entry', name: 'code', label: 'Barcode' } as never;
const column = { component: 'BarcodesImage', custom: 'column', name: 'code', label: 'Barcode' } as never;

runPluginElements({
    load: () => import('../src/barcodes.js'),
    cases: [
        {
            name: 'a field that holds a code',
            kind: 'field',
            component: 'BarcodesInput',
            label: 'Barcode',
            helperText: 'The digits under the bars.',
            props: { props: { format: 'ean_13', camera: null }, value: '4006381333931' },
            input: { value: '96385074', detail: '96385074' },
        },
        {
            name: 'a field that the user empties',
            kind: 'field',
            component: 'BarcodesInput',
            label: 'Barcode',
            props: { props: { format: 'code_128', camera: null }, value: 'ORD-1042' },
            input: { value: '', detail: null },
        },
        {
            name: 'a disabled field with an error',
            kind: 'field',
            component: 'BarcodesInput',
            label: 'Barcode',
            props: {
                props: { format: 'code_128', camera: null },
                value: null,
                disabled: true,
                error: 'The code is taken.',
            },
        },
        {
            name: "a record's code",
            kind: 'entry',
            component: 'BarcodesImage',
            props: { component: entry, props: { format: 'qr_code', hasText: true }, value: 'https://example.com/live' },
            expect: [{ role: 'img', name: 'https://example.com/live' }],
        },
        {
            name: 'a code in a list',
            kind: 'column',
            component: 'BarcodesImage',
            props: { column, props: { format: 'ean_13', hasText: true }, value: '4006381333931', record: {} as never },
            expect: [{ role: 'img', name: '4006381333931' }],
        },
        {
            name: 'a code that its format refuses',
            kind: 'entry',
            component: 'BarcodesImage',
            props: { component: entry, props: { format: 'ean_13', hasText: true }, value: 'ORD-1042' },
            expect: [{ text: 'ORD-1042' }],
        },
        {
            name: 'the button of the top bar',
            kind: 'hook',
            component: 'BarcodesScan',
            props: { props: scan },
            expect: [{ role: 'button', name: 'Scan' }],
        },
        {
            name: 'the sheets of labels',
            kind: 'page',
            component: 'BarcodesLabels',
            props: { props: labels },
            expect: [
                { role: 'combobox', name: 'Paper' },
                { role: 'combobox', name: 'Copies' },
                { role: 'spinbutton', name: 'Start at label' },
                { role: 'button', name: 'Print' },
                { role: 'region', name: 'Preview of the sheets' },
            ],
        },
    ],
});
