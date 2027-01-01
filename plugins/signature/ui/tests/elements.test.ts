// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { entryProps, padProps, saved } from './fixtures';

/*
 * The Signature plugin's custom elements against the element contract, hosted as every renderer hosts them, with no
 * renderer.
 */

const entry = { component: 'SignatureEntry', custom: 'entry', name: 'receipt', label: 'Received by' } as never;
const component = {
    component: 'SignaturePad',
    custom: 'field' as const,
    name: 'receipt',
    label: 'Received by',
    required: false,
};
const upload = () => Promise.resolve('token');

runPluginElements({
    load: () => import('../src/signature.js'),
    cases: [
        {
            name: 'the field of an unsigned record',
            kind: 'field',
            component: 'SignaturePad',
            label: 'Received by',
            helperText: 'Hand the tablet over.',
            props: { component, props: padProps, value: null, upload },
            input: { value: 'Mai', detail: { signer: 'Mai' } },
            expect: [
                { role: 'img', name: 'Sign here' },
                { role: 'button', name: 'Undo' },
                { role: 'button', name: 'Clear' },
                { role: 'button', name: 'Use the name as the signature' },
                { role: 'button', name: 'Accept' },
                { text: 'I received the parcels in good order.' },
            ],
        },
        {
            name: 'the field of a signed record',
            kind: 'field',
            component: 'SignaturePad',
            label: 'Received by',
            props: { component, props: padProps, value: saved, upload },
            expect: [{ role: 'img', name: 'Signature of Nguyễn Thị Ánh' }, { text: 'Signed on Nov 11, 2026, 9:30 AM' }],
        },
        {
            name: 'the field of a signed record, for a user who may clear it',
            kind: 'field',
            component: 'SignaturePad',
            label: 'Received by',
            props: { component, props: padProps, value: { ...saved, clearable: true }, upload },
            expect: [{ role: 'button', name: 'Clear the signature' }],
        },
        {
            name: 'the field with an error',
            kind: 'field',
            component: 'SignaturePad',
            label: 'Received by',
            props: { component, props: padProps, value: { signer: 'Mai' }, upload, error: 'Accept the signature.' },
        },
        {
            name: 'the disabled field of an unsigned record',
            kind: 'field',
            component: 'SignaturePad',
            label: 'Received by',
            props: { component, props: padProps, value: null, upload, disabled: true },
            expect: [{ text: 'Not signed' }],
        },
        {
            name: "a record's signature",
            kind: 'entry',
            component: 'SignatureEntry',
            props: { component: entry, props: entryProps, value: { ...saved, method: 'typed' } },
            expect: [
                { role: 'img', name: 'Signature of Nguyễn Thị Ánh' },
                { text: 'Nguyễn Thị Ánh' },
                { text: 'Signed with a typed name on Nov 11, 2026, 9:30 AM' },
            ],
        },
        {
            name: 'a record that nobody signed',
            kind: 'entry',
            component: 'SignatureEntry',
            props: { component: entry, props: entryProps, value: null },
            expect: [{ text: 'Not signed' }],
        },
    ],
});
