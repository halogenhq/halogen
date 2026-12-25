// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { options, topics, topicsField } from './fixtures';

// The Tags plugin's element against the element contract, hosted as every renderer hosts it, with no renderer.
runPluginElements({
    load: () => import('../src/halogen-tags.js'),
    cases: [
        {
            name: 'the field with two topics',
            kind: 'field',
            component: 'SpatieTagsInput',
            label: 'Topics',
            helperText: 'What the meetup is about.',
            props: { component: topicsField(), value: topics, options },
            expect: [
                { role: 'button', name: 'Remove Rust' },
                { role: 'button', name: 'Remove WebAssembly' },
            ],
        },
        {
            name: 'the field of a record without topics',
            kind: 'field',
            component: 'SpatieTagsInput',
            label: 'Topics',
            props: { component: topicsField(), value: null, options },
        },
        {
            name: 'the field with an error, disabled',
            kind: 'field',
            component: 'SpatieTagsInput',
            label: 'Topics',
            props: {
                component: topicsField(),
                value: topics,
                options,
                error: 'Choose one of the tags that exist.',
                disabled: true,
            },
        },
    ],
});
