// @vitest-environment jsdom
import { Editor } from '@tiptap/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { holdPlace, holds, imageSource, placeBlock, toContent, toValue } from './rich-editor-content';
import { CustomBlock, editorExtensions, type EditorSettings } from './rich-editor-extensions';

const settings: EditorSettings = {
    placeholder: '',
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
};

let editor: Editor;

function open(content: string): Editor {
    editor = new Editor({
        content,
        extensions: editorExtensions(settings, {
            registered: [],
            block: CustomBlock,
            isMenuOpen: () => false,
            edit: () => {},
            source: () => undefined,
        }),
    });
    return editor;
}

afterEach(() => {
    editor?.destroy();
    vi.unstubAllGlobals();
});

describe('toContent', () => {
    const urls = { 'attachments/a.png': 'https://cdn.test/a.png' };

    it('shows attached images from their URLs', () => {
        expect(toContent('<p><img data-id="attachments/a.png"></p>', urls)).toBe(
            '<p><img data-id="attachments/a.png" src="https://cdn.test/a.png"></p>',
        );
        const document = { type: 'doc', content: [{ type: 'image', attrs: { id: 'attachments/a.png' } }] };
        expect(toContent(document, urls)).toEqual({
            type: 'doc',
            content: [{ type: 'image', attrs: { id: 'attachments/a.png', src: 'https://cdn.test/a.png' } }],
        });
    });

    it('leaves a text without one, and is empty for none', () => {
        expect(toContent('<p>Plain</p>', urls)).toBe('<p>Plain</p>');
        expect(toContent(null, urls)).toBe('');
    });
});

describe('toValue', () => {
    it('is empty for one empty paragraph, but not for an empty table', () => {
        expect(toValue(open('<p></p>'), false, false)).toBe('');
        expect(toValue(editor, false, true)).toBeNull();
        expect(toValue(editor, true, false)).toBeNull();
        editor.commands.insertTable({ rows: 1, cols: 1 });
        expect(toValue(editor, false, true)).toContain('<table');
    });

    it('is the document or its HTML', () => {
        expect(toValue(open('<p>Hello</p>'), false, false)).toBe('<p>Hello</p>');
        expect(toValue(editor, true, false)).toMatchObject({ type: 'doc' });
    });
});

describe('holds', () => {
    it("compares documents, whatever the order of an element's attributes, or a last empty line", () => {
        open('<p>Hello <strong>you</strong></p><ul><li><p>One</p></li></ul>');
        expect(holds(editor, '<p>Hello <b>you</b></p><ul><li>One</li></ul><p></p>')).toBe(true);
        expect(holds(editor, '<p>Hello</p>')).toBe(false);
    });
});

describe('holdPlace', () => {
    const file = new File([''], 'a.png');
    const image = (token: string) => `<img alt="" data-id="${token}">`;
    beforeEach(() => void vi.stubGlobal('URL', Object.assign(URL, { createObjectURL: () => 'blob:a' })));

    it("shows the image from the page's preview, and leaves the cursor after it", () => {
        holdPlace(open('<p>One</p><p>Two</p>')).insert('token', file);
        expect(toValue(editor, false, false)).toContain('<img alt="" data-id="token">');
        expect(imageSource('token', undefined)).toBe('blob:a');
        expect(imageSource('token', { token: '/stored.png' })).toBe('/stored.png');
        expect(editor.state.selection.empty).toBe(true);
    });

    it('goes where the files were let go, and stays where the editor has no text there', () => {
        open('<p>One</p><p>Two</p>');
        const place = vi.spyOn(editor.view, 'posAtCoords').mockReturnValue({ pos: 7, inside: 5, affinity: 1 });
        holdPlace(editor, new MouseEvent('drop') as DragEvent);
        expect(editor.state.selection.from).toBe(7);
        place.mockReturnValue(null);
        holdPlace(editor, new MouseEvent('drop') as DragEvent);
        expect(editor.state.selection.from).toBe(7);
    });

    it('keeps the place while the user writes on elsewhere, whose cursor stays', () => {
        open('<p>One</p><p>Two</p>').commands.setTextSelection(4);
        const first = holdPlace(editor);
        const second = holdPlace(editor);
        editor.commands.insertContentAt(1, 'Day ');
        editor.chain().setTextSelection(13).insertContent(' th').run();
        first.insert('a', file);
        first.insert('b', file);
        second.insert('c', file);
        editor.commands.insertContent('ree');
        expect(editor.getHTML()).toBe(`<p>Day One</p>${image('a')}${image('b')}${image('c')}<p>Two three</p>`);
        first.release();
        second.release();
    });
});

describe('placeBlock', () => {
    it('goes in after the selection, or in place of the one at a position', () => {
        placeBlock(open('<p>One</p>'), { id: 'quote', config: { by: 'Ann' } }, undefined);
        let pos = -1;
        editor.state.doc.descendants((node, at) => void (node.type.name === 'customBlock' && (pos = at)));
        placeBlock(editor, { id: 'quote', config: { by: 'Bo' } }, pos);
        const html = editor.getHTML();
        expect(html.match(/data-type="customBlock"/g)).toHaveLength(1);
        expect(html).toContain('Bo');
    });
});
