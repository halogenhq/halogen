import intlify from '@intlify/eslint-plugin-svelte';
import typescript from '@typescript-eslint/parser';
import tailwind from 'eslint-plugin-better-tailwindcss';
import oxlint from 'eslint-plugin-oxlint';
import parser from 'svelte-eslint-parser';

// oxlint lints the scripts, the components' included, and can't parse the markup, so ESLint lints the markup alone: its
// text and its class attributes, as oxlint lints a script's (D17). The rules that oxlint runs stay off here.
export default [
    { ignores: ['**/*.{js,ts}'] },
    {
        files: ['src/**/*.svelte'],
        languageOptions: { parser, parserOptions: { parser: typescript, sourceType: 'module' } },
        plugins: { '@intlify/svelte': intlify, 'better-tailwindcss': tailwind },
        rules: {
            // The text between tags and in these attributes, as `react/jsx-no-literals` checks the React renderer's.
            '@intlify/svelte/no-raw-text': [
                'error',
                {
                    ignorePattern: '^[^\\p{L}]*$',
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
                        {
                            kind: 'attribute',
                            name: '^class$',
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
        files: ['src/components/ui/**/*.svelte'],
        rules: { 'better-tailwindcss/no-restricted-classes': 'off', '@intlify/svelte/no-raw-text': 'off' },
    },
    { files: ['src/test/**'], rules: { '@intlify/svelte/no-raw-text': 'off' } },
    ...oxlint.buildFromOxlintConfigFile('./.oxlintrc.json'),
];
