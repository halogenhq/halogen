import { isObject } from './json';

const HEADINGS = ['h1', 'h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type TextLine = { tag: 'p' | (typeof HEADINGS)[number]; text: string };

const CELL = /<(t[dh])\b.*?<\/\1>/gis;
const BLOCK_END = /<\/(?:p|h[1-6]|li|pre|summary|figcaption|tr)>/i;

// The words of a rich editor's value, its HTML or its document, a line for each block of text, and one for a table's
// row. Text alone, for what holds the room of the editor until it loads: no markup of the value is drawn.
/** @internal */
export function richTextLines(value: unknown): TextLine[] {
    if (typeof value !== 'string') return linesOf(value);
    const rows = value.replace(CELL, (cell) => ` ${withoutTags(cell)}`);
    return rows.split(BLOCK_END).flatMap((block) => {
        const heading = /<(h[1-6])\b[^>]*>[^<]*(?:<(?!h[1-6]\b)[^<]*)*$/i.exec(block);
        return line(heading?.[1].toLowerCase(), withoutTags(block));
    });
}

const withoutTags = (html: string) => html.replace(/<[^>]*>/g, '');

function linesOf(node: unknown): TextLine[] {
    if (!isObject(node) || !Array.isArray(node.content)) return [];
    if (node.type === 'heading') return line(`h${isObject(node.attrs) ? node.attrs.level : ''}`, textOf(node));
    const holdsText = node.content.some((child) => isObject(child) && typeof child.text === 'string');
    return holdsText || node.type === 'tableRow' ? line('p', textOf(node)) : node.content.flatMap(linesOf);
}

function textOf(node: unknown): string {
    if (!isObject(node)) return '';
    if (typeof node.text === 'string') return node.text;
    return Array.isArray(node.content) ? node.content.map(textOf).join('') : '';
}

function line(tag: string | undefined, text: string): TextLine[] {
    if (text.trim() === '') return [];
    return [{ tag: HEADINGS.find((heading) => heading === tag) ?? 'p', text }];
}
