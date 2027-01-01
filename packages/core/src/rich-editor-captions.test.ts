// @vitest-environment jsdom
import { Editor } from '@tiptap/core';
import { NodeSelection } from '@tiptap/pm/state';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { captionImage } from './rich-editor-captions';
import { holdPlace, holds, placeBlock, toValue } from './rich-editor-content';
import { CustomBlock, editorExtensions } from './rich-editor-extensions';
import { ALT_TEXT_PROMPT, floatingNode } from './rich-editor-tools';

const IMAGE = '<img src="/room.jpg" alt="Rows of chairs">';
const FIGURE = `<figure>${IMAGE}<figcaption>The room</figcaption></figure>`;

let editor: Editor;

function open(content: string): Editor {
    editor = new Editor({
        content,
        extensions: editorExtensions(
            {
                placeholder: 'Write the post',
                captionPlaceholder: 'Write a caption',
                linkProtocols: [],
                colors: [],
                resizableImages: false,
                expand: 'Expand',
                collapse: 'Collapse',
                url: '/admin/posts/editor/body',
                blocks: [{ id: 'quote', label: 'Quote' }],
                mentions: false,
                mergeTags: [],
                collaborative: false,
            },
            {
                registered: [],
                block: CustomBlock,
                isMenuOpen: () => false,
                edit: () => {},
                source: () => undefined,
            },
        ),
    });
    return editor;
}

const html = () => toValue(editor, false, false);
// ProseMirror reads the code of a key that it handles itself.
const press = (key: string, keyCode?: number) =>
    editor.view.dom.dispatchEvent(new KeyboardEvent('keydown', { key, keyCode, bubbles: true, cancelable: true }));

function find(name: string): number {
    let found = -1;
    editor.state.doc.descendants((node, pos) => void (found < 0 && node.type.name === name && (found = pos)));
    return found;
}

const selected = () =>
    editor.state.selection instanceof NodeSelection ? editor.state.selection.node.type.name : undefined;
const inside = () => editor.state.selection.$from.parent;

afterEach(() => {
    editor?.destroy();
    vi.unstubAllGlobals();
});

describe('a caption', () => {
    it('opens and is stored as a figure, in HTML and in the document', () => {
        open(`<p>One</p>${FIGURE}<p>Two</p>`);
        expect(html()).toBe(`<p>One</p>${FIGURE}<p>Two</p>`);
        expect(toValue(editor, true, false)).toMatchObject({
            content: [
                { type: 'paragraph' },
                {
                    type: 'figure',
                    content: [
                        { type: 'image', attrs: { src: '/room.jpg', alt: 'Rows of chairs' } },
                        { type: 'figcaption', content: [{ type: 'text', text: 'The room' }] },
                    ],
                },
                { type: 'paragraph' },
            ],
        });
        expect(holds(editor, `<p>One</p>${FIGURE}<p>Two</p>`)).toBe(true);
    });

    it('is none where an image stands alone, or where a figure holds something else', () => {
        open(`<p>One</p>${IMAGE}<p>Two</p>`);
        expect(html()).toBe(`<p>One</p>${IMAGE}<p>Two</p>`);
        editor.commands.setContent(`<figure>${IMAGE}<figcaption> </figcaption></figure><p>Two</p>`);
        expect(html()).toBe(`${IMAGE}<p>Two</p>`);
        editor.commands.setContent('<figure><p>Quote</p><figcaption>Ann</figcaption></figure>');
        expect(html()).toBe('<p>Quote</p><p>Ann</p>');
        editor.commands.setContent(`<figure>${IMAGE}</figure><p>Two</p>`);
        expect(html()).toBe(`${IMAGE}<p>Two</p>`);
    });

    it('starts empty, which changes nothing stored until the user writes it', () => {
        const stored = `<p>One</p>${IMAGE}<p>Two</p>`;
        open(stored).commands.setNodeSelection(5);
        captionImage(editor);
        expect(inside().type.name).toBe('figcaption');
        expect(editor.view.dom.querySelector('figcaption')?.dataset.placeholder).toBe('Write a caption');
        expect(html()).toBe(stored);
        expect(holds(editor, stored)).toBe(true);
        editor.commands.insertContent('The room');
        expect(html()).toBe(`<p>One</p>${FIGURE}<p>Two</p>`);

        editor.commands.setNodeSelection(find('figure'));
        captionImage(editor);
        editor.commands.insertContent(' at six');
        expect(html()).toContain('<figcaption>The room at six</figcaption>');
    });

    it('goes wherever its image goes, whose toolbar and alternative text stay its own', () => {
        open(`<p>One</p>${FIGURE}<p>Two</p>`).commands.setNodeSelection(find('image'));
        expect(selected()).toBe('figure');
        expect(floatingNode(editor, ['image'])?.name).toBe('image');
        ALT_TEXT_PROMPT.write(editor, 'Empty chairs');
        expect(ALT_TEXT_PROMPT.read(editor)).toBe('Empty chairs');
        expect(html()).toContain('<img src="/room.jpg" alt="Empty chairs"><figcaption>The room</figcaption>');
        editor.commands.deleteSelection();
        expect(html()).toBe('<p>One</p><p>Two</p>');
    });

    it('stays as a paragraph where its image goes without it', () => {
        open(`<p>One</p>${FIGURE}<p>Two</p>`);
        const image = find('image');
        editor.view.dispatch(editor.state.tr.delete(image, image + 1));
        expect(html()).toBe('<p>One</p><p>The room</p><p>Two</p>');
    });
});

describe('the keyboard', () => {
    it('goes down into the caption, and back up to the image', () => {
        open(`<p>One</p>${FIGURE}<p>Two</p>`);
        for (const key of ['ArrowDown', 'ArrowRight']) {
            editor.commands.setNodeSelection(find('figure'));
            press(key);
            expect(inside().type.name).toBe('figcaption');
            expect(editor.state.selection.$from.parentOffset).toBe(0);
        }
        press('ArrowLeft', 37);
        expect(selected()).toBe('figure');
    });

    it('leaves the caption with Enter for the line below, or for a new one', () => {
        open(`${FIGURE}<p>Two</p>`).commands.setTextSelection(find('figcaption') + 4);
        press('Enter');
        expect(html()).toBe(`${FIGURE}<p></p><p>Two</p>`);
        editor.commands.setTextSelection(find('figcaption') + 4);
        press('Enter');
        expect(html()).toBe(`${FIGURE}<p></p><p>Two</p>`);
        expect(editor.state.selection.from).toBe(find('paragraph') + 1);
    });

    it('takes an empty caption away with Backspace, and keeps the image', () => {
        open(`${IMAGE}<p>Two</p>`).commands.setNodeSelection(0);
        captionImage(editor);
        press('Backspace');
        expect(selected()).toBe('image');
        expect(find('figure')).toBe(-1);
        expect(html()).toBe(`${IMAGE}<p>Two</p>`);

        editor.commands.setContent(`${FIGURE}<p>Two</p>`);
        editor.commands.setTextSelection(find('figcaption') + 1);
        press('Backspace');
        expect(html(), 'a caption with words stays').toBe(`${FIGURE}<p>Two</p>`);
    });
});

describe('what goes in from a caption', () => {
    it('goes below the figure', () => {
        vi.stubGlobal('URL', Object.assign(URL, { createObjectURL: () => 'blob:a' }));
        open(`${FIGURE}<p>Two</p>`).commands.setTextSelection(find('figcaption') + 4);
        holdPlace(editor).insert('token', new File([''], 'a.png'));
        expect(html()).toBe(`${FIGURE}<img alt="" data-id="token"><p>Two</p>`);

        editor.commands.setContent(`${FIGURE}<p>Two</p>`);
        editor.commands.setTextSelection(find('figcaption') + 4);
        placeBlock(editor, { id: 'quote', config: {} }, undefined);
        expect(html()).toBe(`${FIGURE}<div data-type="customBlock" data-id="quote" data-config="{}"></div><p>Two</p>`);
    });
});
