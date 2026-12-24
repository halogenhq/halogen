import typescript from '@typescript-eslint/parser';
import tailwind from 'eslint-plugin-better-tailwindcss';
import oxlint from 'eslint-plugin-oxlint';
import vue from 'eslint-plugin-vue';
import parser from 'vue-eslint-parser';

// oxlint lints the scripts, the single-file components' included, and can't parse a `<template>`, so ESLint lints the
// templates alone: their text and their class attributes, as oxlint lints a script's (D17). The rules that oxlint runs
// stay off here.
export default [
    { ignores: ['**/*.{js,ts}'] },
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
        // The registry's files keep its classes and its words.
        files: ['src/components/ui/**/*.vue'],
        rules: { 'better-tailwindcss/no-restricted-classes': 'off', 'vue/no-bare-strings-in-template': 'off' },
    },
    ...oxlint.buildFromOxlintConfigFile('./.oxlintrc.json'),
];
