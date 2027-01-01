/** @module @internal */

// `@halogenhq/core/markdown-edit`: what a tool of the Markdown editor writes into its text.
import type { MarkdownEditorTool } from './contract.gen';

// `insert` replaces `from..to`, then the selection is `select`.
export type Edit = { from: number; to: number; insert: string; select: [number, number] };

// Undo and redo run the textarea's own, and attaching opens a picker.
type MarkdownTool = Exclude<MarkdownEditorTool, 'undo' | 'redo' | 'attachFiles'>;

// Puts the cursor of `element` where `dropped` let its files go, as a browser does with text, or leaves it in place in a
// browser that doesn't say where that is.
export function placeCursor(element: HTMLTextAreaElement, { clientX, clientY }: DragEvent): void {
    const caret = document.caretPositionFromPoint?.(clientX, clientY);
    if (caret?.offsetNode === element) element.setSelectionRange(caret.offset, caret.offset);
    element.focus();
}

// A mark wraps the selection, or unwraps it when it is wrapped already; a block prefixes or unprefixes each line it
// covers; a code block fences the lines; a table goes in on lines of its own.
export function markdownEdit(text: string, start: number, end: number, tool: MarkdownTool): Edit {
    switch (tool) {
        case 'bold':
            return wrap(text, start, end, '**');
        case 'italic':
            return wrap(text, start, end, '_');
        case 'strike':
            return wrap(text, start, end, '~~');
        case 'link': {
            const selected = text.slice(start, end);
            const insert = `[${selected}]()`;
            // With a selection, the cursor goes where the address is typed; without one, where the text is.
            const cursor = selected === '' ? start + 1 : start + insert.length - 1;
            return { from: start, to: end, insert, select: [cursor, cursor] };
        }
        case 'heading':
            return prefixLines(text, start, end, () => '## ', /^#{1,6} /);
        case 'blockquote':
            return prefixLines(text, start, end, () => '> ', /^> ?/);
        case 'bulletList':
            return prefixLines(text, start, end, () => '- ', /^[-*+] /);
        case 'orderedList':
            return prefixLines(text, start, end, (index) => `${index + 1}. `, /^\d+\. /);
        case 'codeBlock': {
            const [from, to] = lineRange(text, start, end);
            const body = text.slice(from, to);
            const insert = `${from > 0 && text[from - 1] !== '\n' ? '\n' : ''}\`\`\`\n${body}\n\`\`\``;
            const cursor = from + insert.length - 4;
            return { from, to, insert, select: body === '' ? [cursor, cursor] : [from + 4, cursor] };
        }
        case 'table': {
            const before =
                start === 0
                    ? ''
                    : text.slice(0, start).endsWith('\n\n')
                      ? ''
                      : text[start - 1] === '\n'
                        ? '\n'
                        : '\n\n';
            const insert = `${before}|  |  |\n| --- | --- |\n|  |  |\n`;
            const cursor = start + before.length + 2;
            return { from: start, to: end, insert, select: [cursor, cursor] };
        }
    }
}

function wrap(text: string, start: number, end: number, mark: string): Edit {
    const size = mark.length;
    if (text.slice(start - size, start) === mark && text.slice(end, end + size) === mark) {
        const inner = text.slice(start, end);
        return { from: start - size, to: end + size, insert: inner, select: [start - size, end - size] };
    }
    const inner = text.slice(start, end);
    return { from: start, to: end, insert: `${mark}${inner}${mark}`, select: [start + size, end + size] };
}

// Takes the prefix off when every line has it.
function prefixLines(
    text: string,
    start: number,
    end: number,
    prefix: (index: number) => string,
    existing: RegExp,
): Edit {
    const [from, to] = lineRange(text, start, end);
    const lines = text.slice(from, to).split('\n');
    const insert = lines.every((line) => existing.test(line))
        ? lines.map((line) => line.replace(existing, '')).join('\n')
        : lines.map((line, index) => prefix(index) + line.replace(existing, '')).join('\n');
    return {
        from,
        to,
        insert,
        select: start === end ? [from + insert.length, from + insert.length] : [from, from + insert.length],
    };
}

function lineRange(text: string, start: number, end: number): [number, number] {
    const lineEnd = text.indexOf('\n', end);
    return [text.lastIndexOf('\n', start - 1) + 1, lineEnd === -1 ? text.length : lineEnd];
}
