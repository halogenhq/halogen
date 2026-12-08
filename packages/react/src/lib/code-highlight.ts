import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags } from '@lezer/highlight';

/**
 * The code's colors, from the design tokens' text colors, which read at 4.5:1 on the panel's surfaces in light and
 * dark alike, where CodeMirror's default style is drawn for a light page. It takes the place of that default.
 */
export const codeHighlighting = syntaxHighlighting(
    HighlightStyle.define([
        { tag: [tags.keyword, tags.bool, tags.null, tags.atom], color: 'var(--color-primary-text)' },
        { tag: [tags.string, tags.inserted], color: 'var(--color-success-text)' },
        { tag: [tags.number, tags.literal], color: 'var(--color-info-text)' },
        { tag: [tags.propertyName, tags.definition(tags.variableName)], color: 'var(--color-warning-text)' },
        { tag: [tags.comment, tags.meta], color: 'var(--color-muted-foreground)', fontStyle: 'italic' },
        { tag: [tags.invalid, tags.deleted], color: 'var(--color-danger-text)' },
    ]),
);
