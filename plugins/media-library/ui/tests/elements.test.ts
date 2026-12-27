// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { hall, labels, logo, photos, uploadField } from './fixtures';

/*
 * The Media library plugin's custom elements against the element contract, hosted as every renderer hosts them, with no
 * renderer.
 */

runPluginElements({
    load: () => import('../src/media-library.js'),
    cases: [
        {
            name: 'the field with a kept image and a document',
            kind: 'field',
            component: 'MediaUpload',
            label: 'Photos',
            helperText: 'The meetup in pictures.',
            props: { ...uploadField(), value: photos, upload: () => Promise.resolve('token') },
            expect: [
                { role: 'textbox', name: 'Name of stage.jpg' },
                { role: 'textbox', name: 'Name of programme.pdf' },
                { role: 'button', name: 'Move stage.jpg down' },
                { role: 'button', name: 'Crop stage.jpg' },
                { role: 'button', name: 'Remove programme.pdf' },
                { text: labels.drop },
            ],
        },
        {
            name: 'the field of a record without media',
            kind: 'field',
            component: 'MediaUpload',
            label: 'Photos',
            props: { ...uploadField(), value: null, upload: () => Promise.resolve('token') },
            expect: [{ text: labels.drop }],
        },
        {
            name: 'the field that offers existing files, with a chosen one',
            kind: 'field',
            component: 'MediaUpload',
            label: 'Photos',
            props: {
                ...uploadField({ existing: true }),
                value: [{ existing: hall.value, name: hall.label }],
                upload: () => Promise.resolve('token'),
                options: {
                    search: () => Promise.resolve([hall, logo]),
                    labels: () => Promise.resolve([hall]),
                },
            },
            expect: [
                { role: 'button', name: labels.existing },
                { role: 'textbox', name: 'Name of Venue hall' },
            ],
        },
        {
            name: 'the field with an error, disabled',
            kind: 'field',
            component: 'MediaUpload',
            label: 'Photos',
            props: {
                ...uploadField(),
                value: photos,
                upload: () => Promise.resolve('token'),
                error: 'The meetup holds at most 12 photos.',
                disabled: true,
            },
        },
    ],
});
