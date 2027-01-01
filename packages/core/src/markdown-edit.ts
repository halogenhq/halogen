/** @module @internal */

// `@halogenhq/core/markdown-edit`: what a tool of the Markdown editor writes into its text.
import type { MarkdownEditorTool } from './contract.gen';

// `insert` replaces `from..to`, then the selection is `select`.
export type Edit = { from: number; to: number; insert: string; select: [number, number] };

// Undo and redo run the textarea's own, and attaching opens a picker.
type MarkdownTool = Exclude<MarkdownEditorTool, 'undo' | 'redo' | 'attachFiles'>;

// Puts the cursor of `element` where `dropped` let its files go, as a browser does with text, or leaves it in place in a
// browser that doesn't say where that is.
function placeCursor(element: HTMLTextAreaElement, { clientX, clientY }: DragEvent): void {
    const caret = document.caretPositionFromPoint?.(clientX, clientY);
    if (caret?.offsetNode === element) element.setSelectionRange(caret.offset, caret.offset);
    element.focus();
}

// Where the images that a user adds together go in the text of `element`, one after the other: at the cursor, or where
// `dropped` let them go. It keeps its place while they upload and the user writes on elsewhere, until `release`.
export function holdPlace(element: HTMLTextAreaElement, dropped?: DragEvent) {
    if (dropped) placeCursor(element, dropped);
    let { value: text, selectionEnd: at } = element;
    const follow = () => {
        at = placeAfterEdit(element, text, at);
        text = element.value;
    };
    element.addEventListener('input', follow);

    return {
        // Puts `image` on a line of its own. A cursor that is still there goes after it.
        edit(image: string): Edit {
            const { value, selectionStart, selectionEnd } = element;
            // A form that fills in another text says so with no event.
            const from = Math.min(at, value.length);
            const insert = `${from > 0 && value[from - 1] !== '\n' ? '\n' : ''}${image}\n`;
            const shift = (cursor: number) => (cursor < from ? cursor : cursor + insert.length);
            const start = selectionEnd === from ? from : selectionStart;
            return { from, to: from, insert, select: [shift(start), shift(selectionEnd)] };
        },
        release: () => element.removeEventListener('input', follow),
    };
}

// Where `at` in `before` is in the text that one edit made of it: after what was written there, or at the cursor if the
// edit took the text around it away.
function placeAfterEdit({ value, selectionEnd }: HTMLTextAreaElement, before: string, at: number): number {
    const rest = before.slice(at);
    if (value.endsWith(rest)) return value.length - rest.length;
    return value.startsWith(before.slice(0, at)) ? at : selectionEnd;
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
