import typescript from '@typescript-eslint/parser';
import tailwind from 'eslint-plugin-better-tailwindcss';
import oxlint from 'eslint-plugin-oxlint';
import vue from 'eslint-plugin-vue';
import parser from 'vue-eslint-parser';

// oxlint lints the scripts, the single-file components' included, and can't parse a `<template>`, so ESLint lints the
// templates alone: their text and their class attributes, as oxlint lints a script's (D17). The rules that oxlint runs
// stay off here.
export default [
    {
        files: ['src/**/*.vue'],
        languageOptions: { parser, parserOptions: { parser: typescript, sourceType: 'module' } },
        plugins: { vue, 'better-tailwindcss': tailwind },
        rules: {
            // The text between tags and in these attributes, as `react/jsx-no-literals` checks the React renderer's.
            'vue/no-bare-strings-in-template': [
                'error',
                {
                    allowlist: ['·', '—', '…', ':', '+', '*', '(', ')'],
                    attributes: {
                        '/.+/': [
                            'aria-label',
                            'aria-description',
                            'aria-valuetext',
                            'alt',
                            'label',
                            'placeholder',
                            'title',
                        ],
                    },
                },
            ],
            'better-tailwindcss/no-restricted-classes': [
                'error',
                {
                    selectors: [
                        { kind: 'attribute', name: '^class$' },
                        {
                            kind: 'attribute',
                            name: '^v-bind:class$',
                            match: [{ type: 'strings' }, { type: 'objectKeys' }],
                        },
                    ],
                    restrict: [
                        {
                            pattern: '-\\[[^\\]]+\\](?:/[^:\\s]+)?!?$',
                            message:
                                "Name the value as a token of core's `css/tokens.css` instead of an arbitrary value.",
                        },
                        {
                            pattern: '(?:^|:)\\[[a-z-]+:[^\\]]+\\]!?$',
                            message: "Write the property as a utility of core's CSS instead of an arbitrary property.",
                        },
                        {
                            pattern: '(?:^|:)-?(?:top|bottom)-[0-9]{2}!?$',
                            message: "Name the offset as a token of core's `css/tokens.css`.",
                        },
                        {
                            pattern: '(?:^|[:-])data-selected[:/]',
                            message:
                                "UI SDK's state attributes are empty strings, which `data-selected:` never matches: write `data-[selected]:`.",
                        },
                    ],
                },
            ],
        },
    },
    {
        // The primitives copy the class strings of the React renderer's, which are shadcn's registry files.
        files: ['src/components/ui/**'],
        rules: { 'better-tailwindcss/no-restricted-classes': 'off' },
    },
    ...oxlint.buildFromOxlintConfigFile('./.oxlintrc.json'),
];
