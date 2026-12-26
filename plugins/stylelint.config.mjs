// A literal color is only a custom property's value, so the panel's colors, its dark mode and its themes reach every
// rule. A color derived from a token passes, such as `color-mix()` or `oklch(from var(..) ..)`, and so does `#0000`,
// the transparent that a minifier writes.
const message = "A color is a design token: read it with var(), or set it as a custom property's value.";

/** @type {import('stylelint').Config} */
export default {
    rules: {
        'color-named': ['never', { ignoreProperties: ['/^--/'], message }],
        'declaration-property-value-disallowed-list': [
            {
                '/^(?!--)/': [
                    '/(?<!url\\([^)]*)#(?!0{4}\\b|0{8}\\b)[\\da-f]{3,8}\\b/i',
                    '/(?<![\\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\\((?!\\s*from\\s+var\\()/i',
                ],
            },
            { message },
        ],
    },
};
