// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';
import { hostForm, props, value } from './fixtures';

/*
 * The plugin's custom element against the element contract, hosted as every renderer hosts it, with no renderer.
 */

const component = {
    component: 'EmailTextsPreview',
    custom: 'entry',
    name: 'preview',
    label: 'Preview',
} as never;

runPluginElements({
    load: () => import('../src/email-texts.js'),
    cases: [
        {
            name: 'the saved text',
            kind: 'entry',
            component: 'EmailTextsPreview',
            props: { component, props, value },
            expect: [{ text: 'Hi Ada & <Co>' }, { role: 'button', name: 'Desktop' }, { role: 'button', name: 'Phone' }],
        },
        {
            name: "the open form's text",
            kind: 'entry',
            component: 'EmailTextsPreview',
            props: {
                component,
                props,
                value,
                form: hostForm({ subject: 'Welcome, {{ first_name }}', body: '<p>Draft</p>' }) as never,
            },
            expect: [{ text: 'Welcome, Ada & <Co>' }],
        },
        {
            name: 'a sample that fails',
            kind: 'entry',
            component: 'EmailTextsPreview',
            props: { component, props, value: { ...value, frame: null, values: {} } },
            expect: [{ text: "The preview can't be drawn." }],
        },
    ],
});
