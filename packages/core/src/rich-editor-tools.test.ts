// @vitest-environment jsdom
import { Editor } from '@tiptap/core';
import { afterEach, describe, expect, it } from 'vitest';
import type { RichEditorTool, TextColor } from './contract.gen';
import type { Translator } from './i18n';
import { CustomBlock, editorExtensions } from './rich-editor-extensions';
import {
    RICH_TEXT_TOOLS,
    colorLabel,
    floatingNode,
    floatingOptions,
    insertMergeTag,
    nodeLabel,
    ALT_TEXT_PROMPT,
    setLink,
    toolStates,
    toolsOf,
    fittingTools,
    visibleGroups,
} from './rich-editor-tools';

const colors: TextColor[] = [{ name: 'red', color: '#b00', darkColor: '#f66' }];
const mergeTags = [{ name: 'first_name', label: 'First name' }];

let editor: Editor;

function open(content: string): Editor {
    editor = new Editor({
        content,
        extensions: editorExtensions(
            {
                placeholder: '',
                captionPlaceholder: 'Write a caption',
                linkProtocols: [],
                colors,
                resizableImages: false,
                expand: 'Expand',
                collapse: 'Collapse',
                url: '',
                blocks: [],
                mentions: false,
                mergeTags,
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

const run = (tool: RichEditorTool) => RICH_TEXT_TOOLS[tool].run!(editor);

afterEach(() => editor?.destroy());

describe('the tools', () => {
    it('say what is on and what can run at the cursor', () => {
        open('<p><strong>Bold</strong></p>').commands.setTextSelection(3);
        const { states, color } = toolStates(editor, ['bold', 'italic', 'table', 'tableDelete', 'undo']);
        expect(states).toEqual({
            bold: { active: true, available: true },
            italic: { active: false, available: true },
            table: { active: false, available: true },
            tableDelete: { active: false, available: false },
            undo: { active: false, available: false },
        });
        expect(color).toBe('');
        editor.chain().selectAll().setTextColor('red').run();
        expect(toolStates(editor, []).color).toBe('red');
    });

    it('turn a grid back into its blocks', () => {
        open('<p>One</p>').commands.setTextSelection(4);
        run('grid');
        expect(toolStates(editor, ['grid', 'gridDelete']).states).toMatchObject({
            grid: { available: false },
            gridDelete: { available: true },
        });
        run('gridAddColumnAfter');
        expect(editor.getHTML()).toContain('data-cols="3"');
        run('gridDelete');
        expect(editor.getHTML()).not.toContain('grid');
    });
});

describe('floatingNode', () => {
    it('is the innermost of the nodes around the cursor', () => {
        open('<p>One</p><blockquote><p>Two</p></blockquote>').commands.setTextSelection(8);
        expect(floatingNode(editor, ['blockquote'])?.name).toBe('blockquote');
        expect(floatingNode(editor, ['blockquote', 'paragraph'])?.name).toBe('paragraph');
        expect(floatingNode(editor, ['table'])).toBeUndefined();
    });
});

describe('floatingOptions', () => {
    it("puts a table's toolbar under it, clear of the main toolbar and of the form's bar", () => {
        document.body.innerHTML =
            '<form><div id="box"><div data-editor-toolbar></div></div><div data-sticky-action-bar></div></form>';
        const place = (selector: string, rect: DOMRect) =>
            (document.querySelector(selector)!.getBoundingClientRect = () => rect);
        place('[data-editor-toolbar]', new DOMRect(0, 60, 300, 40));
        place('[data-sticky-action-bar]', new DOMRect(0, window.innerHeight - 90, 300, 90));
        const box = () => document.querySelector<HTMLElement>('#box');
        const table = floatingOptions(open('<p></p>'), box, 'table');
        const padding = { top: 100, bottom: 106 };
        expect(table.placement).toBe('bottom-start');
        expect(table.flip()).toMatchObject({ fallbackPlacements: ['right-start'], padding });
        expect(table.shift?.()).toMatchObject({ crossAxis: true, padding });
        expect(table.hide()).toMatchObject({ padding });
        const text = floatingOptions(editor, box, 'paragraph');
        expect(text.placement).toBe('top-start');
        expect(text.hide()).toMatchObject({ padding: { top: 100, bottom: 90 } });

        // A main toolbar that doesn't stick scrolls away, and the page's header stays.
        place('[data-editor-toolbar]', new DOMRect(0, -200, 300, 40));
        document.documentElement.style.scrollPaddingTop = '64px';
        expect(text.hide()).toMatchObject({ padding: { top: 64, bottom: 90 } });
        document.documentElement.style.scrollPaddingTop = '';
    });

    it("keeps a tall table's toolbar on its rows, clear of the one that holds the cursor", () => {
        const rows = Array.from({ length: 10 }, (_, row) => `<tr><td>${row}</td></tr>`).join('');
        open(`<p>Over</p><table><tbody>${rows}</tbody></table><p>Under</p>`);
        // Rows of 50 px from 300 down, in a page whose window starts at 200.
        const trs = [...editor.view.dom.querySelectorAll('tr')];
        trs.forEach((tr, row) => (tr.getBoundingClientRect = () => new DOMRect(0, 100 + row * 50, 300, 50)));
        const place = (y: number, row: number, placement = 'bottom-start') => {
            editor.commands.setTextSelection(editor.view.posAtDOM(trs[row].querySelector('p')!, 0));
            const { limiter } = floatingOptions(editor, () => null, 'table').shift!();
            return limiter.fn({
                x: 0,
                y,
                placement,
                rects: { reference: { y: 300, height: 500 }, floating: { height: 40 } },
                elements: { reference: { getBoundingClientRect: () => ({ top: 100 }) } },
            }).y;
        };
        expect(place(700, 0)).toBe(700);
        expect(place(700, 8)).toBe(700 - 48 - 8);
        expect(place(250, 5)).toBe(300 - 8);
        expect(place(310, 0)).toBe(350);
        expect(place(900, 0)).toBe(800);
        expect(place(900, 0, 'right-start')).toBe(760);
    });
});

describe('what a menu inserts', () => {
    it('links the selection, and takes the link off for an empty address', () => {
        open('<p>One</p>').commands.selectAll();
        setLink(editor, ' https://forge.test ');
        expect(editor.getAttributes('link').href).toBe('https://forge.test');
        setLink(editor, ' ');
        expect(editor.getHTML()).toBe('<p>One</p>');
    });

    it("describes the image that the selection holds, or says that it's decorative", () => {
        open('<p>One</p><img src="/a.png" alt="a.png">').commands.setNodeSelection(5);
        expect(ALT_TEXT_PROMPT.read(editor)).toBe('a.png');
        ALT_TEXT_PROMPT.write(editor, ' A map of the venue ');
        expect(editor.getHTML()).toContain('<img src="/a.png" alt="A map of the venue">');
        ALT_TEXT_PROMPT.write(editor, ' ');
        expect(editor.getHTML()).toContain('<img src="/a.png" alt="">');
    });

    it('writes a merge tag with a space after it', () => {
        insertMergeTag(open('<p></p>'), mergeTags[0]);
        expect(editor.getHTML()).toBe(
            '<p><span data-type="mergeTag" data-id="first_name">{{ First name }}</span> </p>',
        );
    });
});

describe('fittingTools', () => {
    it('keeps the first tools of a group that has no room', () => {
        expect(fittingTools([180, 80], [28, 28, 28, 28, 28, 28], 200, 28)).toEqual({ groups: 0, tools: 5 });
        expect(fittingTools([180, 80], [28, 28, 28, 28, 28, 28], 270, 28)).toEqual({ groups: 2, tools: 0 });
        expect(fittingTools([180, 80], [28, 28, 28, 28, 28, 28], 220, 28)).toEqual({ groups: 1, tools: 0 });
    });
});

describe('visibleGroups', () => {
    it('shows every group that fits, or those that fit beside the menu', () => {
        expect(visibleGroups([100, 80, 60], 240, 28)).toBe(3);
        expect(visibleGroups([100, 80, 60], 239, 28)).toBe(2);
        expect(visibleGroups([100, 80, 60], 213, 28)).toBe(1);
        expect(visibleGroups([100, 80, 60], 90, 28)).toBe(0);
    });
});

describe('the names', () => {
    const t = ((key: string) => key) as Translator;

    it("are the catalog's for what Halogen knows, and else what the server sent", () => {
        expect([nodeLabel('table', t), nodeLabel('callout', t)]).toEqual(['forms.fields.editor.table', 'callout']);
        expect(colorLabel(colors[0], t)).toBe('forms.fields.editor.color_red');
        expect(colorLabel({ ...colors[0], label: 'Brand' }, t)).toBe('Brand');
        expect(colorLabel({ ...colors[0], name: 'brand' }, t)).toBe('brand');
    });

    it('include the tools of a dropdown', () => {
        expect(toolsOf([['bold', { label: 'Heading', tools: ['h1', 'h2'] }], ['undo']])).toEqual([
            'bold',
            'h1',
            'h2',
            'undo',
        ]);
    });
});
