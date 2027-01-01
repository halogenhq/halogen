// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { hall, labels, languages, logo, photos, properties, stage, textsField, uploadField } from './fixtures';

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
            name: 'the field whose media have texts',
            kind: 'field',
            component: 'MediaUpload',
            label: 'Photos',
            props: {
                ...uploadField({ properties }),
                value: [{ ...stage, properties: { alt: null, caption: null, credit: 'Lan Phan' }, decorative: false }],
                upload: () => Promise.resolve('token'),
            },
            expect: [
                { role: 'button', name: 'Edit details of stage.jpg' },
                { text: 'Lan Phan' },
                { text: labels.noAlternativeText },
            ],
        },
        {
            name: 'the texts of one media',
            kind: 'field',
            component: 'MediaTexts',
            label: 'Texts',
            helperText: 'For the site.',
            props: {
                ...textsField(),
                value: {
                    mimeType: 'image/jpeg',
                    properties: { alt: 'A full hall', caption: null, credit: 'Lan Phan' },
                    decorative: false,
                },
            },
            expect: [
                { role: 'textbox', name: 'Texts Alternative text' },
                { role: 'checkbox', name: labels.decorative },
                { role: 'textbox', name: 'Caption' },
                { role: 'textbox', name: 'Credit' },
            ],
            input: {
                value: 'The stage',
                detail: {
                    mimeType: 'image/jpeg',
                    properties: { alt: 'The stage', caption: null, credit: 'Lan Phan' },
                    decorative: false,
                },
            },
        },
        {
            name: 'the texts in two languages, with an error',
            kind: 'field',
            component: 'MediaTexts',
            label: 'Texts',
            props: {
                ...textsField({
                    properties: properties.map((property) => ({
                        ...property,
                        translatable: property.key === 'alt',
                    })),
                    languages,
                }),
                value: {
                    mimeType: 'image/jpeg',
                    properties: { alt: { en: 'A full hall', vi: null }, caption: null },
                    decorative: false,
                },
                error: 'Alternative text (English) of stage.jpg is required.',
            },
            expect: [
                { role: 'textbox', name: 'Texts Alternative text (English)' },
                { role: 'textbox', name: 'Alternative text (Vietnamese)' },
                { text: labels.notEditable },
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
