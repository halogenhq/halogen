import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags } from '@lezer/highlight';

// From the design tokens' text colors, which read at 4.5:1 on the panel's surfaces in light and dark alike, where
// CodeMirror's default style is drawn for a light page.
export const codeHighlighting = syntaxHighlighting(
    HighlightStyle.define([
        { tag: [tags.keyword, tags.bool, tags.null, tags.atom], color: 'var(--primary-text)' },
        { tag: [tags.string, tags.inserted], color: 'var(--success-text)' },
        { tag: [tags.number, tags.literal], color: 'var(--info-text)' },
        { tag: [tags.propertyName, tags.definition(tags.variableName)], color: 'var(--warning-text)' },
        { tag: [tags.comment, tags.meta], color: 'var(--color-muted-foreground)', fontStyle: 'italic' },
        { tag: [tags.invalid, tags.deleted], color: 'var(--destructive)' },
    ]),
);
