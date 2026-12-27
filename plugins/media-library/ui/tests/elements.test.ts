// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { hall, labels, logo, photos, uploadField } from './fixtures';

/*
 * The Media library plugin's custom elements against the element contract, hosted as every renderer hosts them, with no
 * renderer.
 */

const entry = { component: 'MediaThumbnails', custom: 'entry', name: 'photos', label: 'Photos' };

const thumbnails = [
    { url: 'https://media.example.com/stage-thumb.jpg', name: 'stage.jpg' },
    { url: null, name: 'programme.pdf' },
];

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
        {
            name: "a list's thumbnails",
            kind: 'column',
            component: 'MediaThumbnails',
            props: {
                column: {
                    component: 'MediaThumbnails',
                    custom: 'column',
                    name: 'photos',
                    label: 'Photos',
                    searchable: false,
                    sortable: false,
                    toggleable: false,
                },
                props: {},
                value: thumbnails,
                record: { key: '1', attributes: {} },
            },
            expect: [
                { role: 'img', name: 'stage.jpg' },
                { role: 'img', name: 'programme.pdf' },
            ],
        },
        {
            name: "a record's thumbnails",
            kind: 'entry',
            component: 'MediaThumbnails',
            props: { component: entry, props: {}, value: thumbnails },
            expect: [{ role: 'img', name: 'stage.jpg' }],
        },
        {
            name: 'a record without thumbnails',
            kind: 'entry',
            component: 'MediaThumbnails',
            props: { component: entry, props: {}, value: null },
        },
    ],
});
