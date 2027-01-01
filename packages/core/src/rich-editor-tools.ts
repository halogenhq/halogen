import type { Editor } from '@tiptap/core';
import { NodeSelection } from '@tiptap/pm/state';
import type { MergeTag, RichEditorTool, RichEditorToolbarItem, TextColor, ToolbarButtonGroup } from './contract.gen';
import type { MessageKey, Translator } from './i18n';
import { isIn } from './rich-editor-extensions';
import { trim } from './whitespace';

// The link, the attachments, the text color, the custom blocks and the merge tags open a control of their own, so they
// have no `run`.
export type RichTextTool = {
    label: MessageKey;
    // The shortcut that the tool's extension binds, in UI SDK's syntax.
    keys?: string;
    run?: (editor: Editor) => void;
    isActive?: (editor: Editor) => boolean;
    can?: (editor: Editor) => boolean;
};

const focus = (editor: Editor) => editor.chain().focus();
const inTable = (editor: Editor) => isIn(editor, 'table');
const inGrid = (editor: Editor) => isIn(editor, 'gridColumn');

export const RICH_TEXT_TOOLS: Record<RichEditorTool, RichTextTool> = {
    bold: {
        label: 'forms.fields.editor.bold',
        keys: 'mod+b',
        run: (editor) => focus(editor).toggleBold().run(),
        isActive: (editor) => editor.isActive('bold'),
    },
    italic: {
        label: 'forms.fields.editor.italic',
        keys: 'mod+i',
        run: (editor) => focus(editor).toggleItalic().run(),
        isActive: (editor) => editor.isActive('italic'),
    },
    underline: {
        label: 'forms.fields.editor.underline',
        keys: 'mod+u',
        run: (editor) => focus(editor).toggleUnderline().run(),
        isActive: (editor) => editor.isActive('underline'),
    },
    strike: {
        label: 'forms.fields.editor.strike',
        keys: 'mod+shift+s',
        run: (editor) => focus(editor).toggleStrike().run(),
        isActive: (editor) => editor.isActive('strike'),
    },
    subscript: {
        label: 'forms.fields.editor.subscript',
        keys: 'mod+,',
        run: (editor) => focus(editor).toggleSubscript().run(),
        isActive: (editor) => editor.isActive('subscript'),
    },
    superscript: {
        label: 'forms.fields.editor.superscript',
        keys: 'mod+.',
        run: (editor) => focus(editor).toggleSuperscript().run(),
        isActive: (editor) => editor.isActive('superscript'),
    },
    code: {
        label: 'forms.fields.editor.code',
        keys: 'mod+e',
        run: (editor) => focus(editor).toggleCode().run(),
        isActive: (editor) => editor.isActive('code'),
    },
    link: { label: 'forms.fields.editor.link', isActive: (editor) => editor.isActive('link') },
    highlight: {
        label: 'forms.fields.editor.highlight',
        keys: 'mod+shift+h',
        run: (editor) => focus(editor).toggleHighlight().run(),
        isActive: (editor) => editor.isActive('highlight'),
    },
    textColor: {
        label: 'forms.fields.editor.text_color',
        isActive: (editor) => editor.isActive('textColor'),
    },
    small: {
        label: 'forms.fields.editor.small',
        run: (editor) => focus(editor).toggleSmall().run(),
        isActive: (editor) => editor.isActive('small'),
    },
    paragraph: {
        label: 'forms.fields.editor.paragraph',
        keys: 'mod+alt+0',
        run: (editor) => focus(editor).setParagraph().run(),
        isActive: (editor) => editor.isActive('paragraph'),
    },
    lead: {
        label: 'forms.fields.editor.lead',
        run: (editor) => focus(editor).toggleLead().run(),
        isActive: (editor) => editor.isActive('lead'),
    },
    h1: heading(1, 'forms.fields.editor.h1'),
    h2: heading(2, 'forms.fields.editor.h2'),
    h3: heading(3, 'forms.fields.editor.h3'),
    h4: heading(4, 'forms.fields.editor.h4'),
    h5: heading(5, 'forms.fields.editor.h5'),
    h6: heading(6, 'forms.fields.editor.h6'),
    alignStart: align('start', 'forms.fields.editor.align_start'),
    alignCenter: align('center', 'forms.fields.editor.align_center', 'mod+shift+e'),
    alignEnd: align('end', 'forms.fields.editor.align_end'),
    alignJustify: align('justify', 'forms.fields.editor.align_justify', 'mod+shift+j'),
    blockquote: {
        label: 'forms.fields.editor.blockquote',
        keys: 'mod+shift+b',
        run: (editor) => focus(editor).toggleBlockquote().run(),
        isActive: (editor) => editor.isActive('blockquote'),
    },
    codeBlock: {
        label: 'forms.fields.editor.code_block',
        keys: 'mod+alt+c',
        run: (editor) => focus(editor).toggleCodeBlock().run(),
        isActive: (editor) => editor.isActive('codeBlock'),
    },
    bulletList: {
        label: 'forms.fields.editor.bullet_list',
        keys: 'mod+shift+8',
        run: (editor) => focus(editor).toggleBulletList().run(),
        isActive: (editor) => editor.isActive('bulletList'),
    },
    orderedList: {
        label: 'forms.fields.editor.ordered_list',
        keys: 'mod+shift+7',
        run: (editor) => focus(editor).toggleOrderedList().run(),
        isActive: (editor) => editor.isActive('orderedList'),
    },
    horizontalRule: {
        label: 'forms.fields.editor.horizontal_rule',
        run: (editor) => focus(editor).setHorizontalRule().run(),
    },
    details: {
        label: 'forms.fields.editor.details',
        run: (editor) => focus(editor).setDetails().run(),
        isActive: (editor) => editor.isActive('details'),
    },
    table: {
        label: 'forms.fields.editor.table',
        run: (editor) => focus(editor).insertTable({ rows: 2, cols: 3, withHeaderRow: true }).run(),
        can: (editor) => !inTable(editor),
    },
    tableAddColumnBefore: inside(inTable, 'forms.fields.editor.table_add_column_before', (editor) =>
        focus(editor).addColumnBefore().run(),
    ),
    tableAddColumnAfter: inside(inTable, 'forms.fields.editor.table_add_column_after', (editor) =>
        focus(editor).addColumnAfter().run(),
    ),
    tableDeleteColumn: inside(inTable, 'forms.fields.editor.table_delete_column', (editor) =>
        focus(editor).deleteColumn().run(),
    ),
    tableAddRowBefore: inside(inTable, 'forms.fields.editor.table_add_row_before', (editor) =>
        focus(editor).addRowBefore().run(),
    ),
    tableAddRowAfter: inside(inTable, 'forms.fields.editor.table_add_row_after', (editor) =>
        focus(editor).addRowAfter().run(),
    ),
    tableDeleteRow: inside(inTable, 'forms.fields.editor.table_delete_row', (editor) =>
        focus(editor).deleteRow().run(),
    ),
    tableMergeCells: inside(
        (editor) => editor.can().mergeCells(),
        'forms.fields.editor.table_merge_cells',
        (editor) => focus(editor).mergeCells().run(),
    ),
    tableSplitCell: inside(
        (editor) => editor.can().splitCell(),
        'forms.fields.editor.table_split_cell',
        (editor) => focus(editor).splitCell().run(),
    ),
    tableToggleHeaderRow: inside(inTable, 'forms.fields.editor.table_toggle_header_row', (editor) =>
        focus(editor).toggleHeaderRow().run(),
    ),
    tableToggleHeaderCell: inside(inTable, 'forms.fields.editor.table_toggle_header_cell', (editor) =>
        focus(editor).toggleHeaderCell().run(),
    ),
    tableDelete: inside(inTable, 'forms.fields.editor.table_delete', (editor) => focus(editor).deleteTable().run()),
    grid: {
        label: 'forms.fields.editor.grid',
        run: (editor) => focus(editor).insertGrid().run(),
        can: (editor) => !inGrid(editor),
    },
    gridAddColumnBefore: inside(inGrid, 'forms.fields.editor.grid_add_column_before', (editor) =>
        focus(editor).addGridColumnBefore().run(),
    ),
    gridAddColumnAfter: inside(inGrid, 'forms.fields.editor.grid_add_column_after', (editor) =>
        focus(editor).addGridColumnAfter().run(),
    ),
    gridDeleteColumn: inside(inGrid, 'forms.fields.editor.grid_delete_column', (editor) =>
        focus(editor).deleteGridColumn().run(),
    ),
    gridDelete: inside(inGrid, 'forms.fields.editor.grid_delete', (editor) => focus(editor).deleteGrid().run()),
    attachFiles: { label: 'forms.fields.editor.attach_files' },
    customBlocks: { label: 'forms.fields.editor.custom_blocks' },
    mergeTags: { label: 'forms.fields.editor.merge_tags' },
    clearFormatting: {
        label: 'forms.fields.editor.clear_formatting',
        run: (editor) => focus(editor).unsetAllMarks().clearNodes().run(),
    },
    undo: {
        label: 'forms.fields.editor.undo',
        keys: 'mod+z',
        run: (editor) => focus(editor).undo().run(),
        can: (editor) => editor.can().undo(),
    },
    redo: {
        label: 'forms.fields.editor.redo',
        keys: 'mod+shift+z',
        run: (editor) => focus(editor).redo().run(),
        can: (editor) => editor.can().redo(),
    },
};

function heading(level: 1 | 2 | 3 | 4 | 5 | 6, label: MessageKey): RichTextTool {
    return {
        label,
        keys: `mod+alt+${level}`,
        run: (editor) => focus(editor).toggleHeading({ level }).run(),
        isActive: (editor) => editor.isActive('heading', { level }),
    };
}

function align(alignment: 'start' | 'center' | 'end' | 'justify', label: MessageKey, keys?: string): RichTextTool {
    return {
        label,
        keys,
        run: (editor) => focus(editor).setTextAlign(alignment).run(),
        isActive: (editor) => editor.isActive({ textAlign: alignment }),
    };
}

// Runs only inside a node, such as a table's.
function inside(can: (editor: Editor) => boolean, label: MessageKey, run: (editor: Editor) => void): RichTextTool {
    return { label, run, can };
}

export type RichTextToolStates = Record<string, { active: boolean; available: boolean }>;

// What the tools show at the cursor, with the key of the text's color there, or `''`.
export function toolStates(editor: Editor, tools: RichEditorTool[]): { states: RichTextToolStates; color: string } {
    const states = tools.map((tool) => {
        const { isActive, can } = RICH_TEXT_TOOLS[tool];
        return [tool, { active: isActive?.(editor) ?? false, available: can?.(editor) ?? true }];
    });
    return {
        states: Object.fromEntries(states) as RichTextToolStates,
        color: (editor.getAttributes('textColor')['data-color'] as string | undefined) ?? '',
    };
}

// By the name of a floating toolbar's node.
const NODE_LABELS: Record<string, MessageKey> = {
    paragraph: 'forms.fields.editor.paragraph',
    heading: 'forms.fields.editor.heading',
    lead: 'forms.fields.editor.lead',
    blockquote: 'forms.fields.editor.blockquote',
    codeBlock: 'forms.fields.editor.code_block',
    bulletList: 'forms.fields.editor.bullet_list',
    orderedList: 'forms.fields.editor.ordered_list',
    image: 'forms.fields.editor.image',
    details: 'forms.fields.editor.details',
    table: 'forms.fields.editor.table',
    grid: 'forms.fields.editor.grid',
};

export function nodeLabel(node: string, t: Translator): string {
    return NODE_LABELS[node] ? t(NODE_LABELS[node]) : node;
}

// The server sends the default colors without a label.
const COLOR_LABELS: Record<string, MessageKey> = {
    red: 'forms.fields.editor.color_red',
    orange: 'forms.fields.editor.color_orange',
    amber: 'forms.fields.editor.color_amber',
    green: 'forms.fields.editor.color_green',
    teal: 'forms.fields.editor.color_teal',
    blue: 'forms.fields.editor.color_blue',
    violet: 'forms.fields.editor.color_violet',
    pink: 'forms.fields.editor.color_pink',
};

export function colorLabel(color: TextColor, t: Translator): string {
    return color.label ?? (COLOR_LABELS[color.name] ? t(COLOR_LABELS[color.name]) : color.name);
}

export const isToolGroup = (item: RichEditorToolbarItem): item is ToolbarButtonGroup => typeof item !== 'string';

// The schema lists a tool, or a dropdown's label with its tools, once each.
export const itemKey = (item: RichEditorToolbarItem): string =>
    isToolGroup(item) ? `${item.label}:${item.tools.join(',')}` : item;

export const groupKey = (group: RichEditorToolbarItem[]): string => group.map(itemKey).join(' ');

// With the dropdowns' tools.
export function toolsOf(groups: RichEditorToolbarItem[][]): RichEditorTool[] {
    return groups.flat().flatMap((item) => (isToolGroup(item) ? item.tools : [item]));
}

// How many of the toolbar's groups fit in `room` beside the overflow menu's button, which is `menu` wide, in pixels.
export function visibleGroups(widths: number[], room: number, menu: number): number {
    if (widths.reduce((sum, width) => sum + width, 0) <= room) return widths.length;
    let used = menu + 6;
    let fits = 0;
    while (fits < widths.length && used + widths[fits] <= room) used += widths[fits++];
    return fits;
}

// The same, and where not even the first group fits, how many of its tools do, whose widths are `tools`.
export function fittingTools(
    groups: number[],
    tools: number[],
    room: number,
    menu: number,
): { groups: number; tools: number } {
    const visible = visibleGroups(groups, room, menu);
    if (visible > 0) return { groups: visible, tools: 0 };
    let used = menu + 6;
    let fits = 0;
    while (fits < tools.length && used + tools[fits] + 2 <= room) used += tools[fits++] + 2;
    return { groups: 0, tools: fits };
}

// That the selection is in, or that it selects, such as an image, with its caption or without.
export function floatingNode(editor: Editor, nodes: string[]): { name: string; at: number } | undefined {
    const { selection } = editor.state;
    if (selection instanceof NodeSelection) {
        const { name } = selection.node.type;
        const selected = name === 'figure' ? 'image' : name;
        if (nodes.includes(selected)) return { name: selected, at: selection.from };
    }
    const { $from } = selection;
    for (let depth = $from.depth; depth > 0; depth--) {
        const { name } = $from.node(depth).type;
        if (nodes.includes(name)) return { name, at: $from.before(depth) };
    }
    return undefined;
}

// A table's toolbar sits over the whole table, whose rows it would cover beside the cell that holds the cursor.
export function floatingAnchor(editor: Editor, nodes: string[]): Element | null {
    const node = floatingNode(editor, nodes);
    const element = node?.name === 'table' ? editor.view.nodeDOM(node.at) : null;
    // The table's box is as wide as the editor, and its rows as their cells.
    return element instanceof Element ? (element.querySelector('tbody') ?? element) : null;
}

const GAP = 8;
// Under a table's toolbar: Tiptap adds the gap over it after the checks of its room.
const ROOM = 2 * GAP;

// Where a floating toolbar goes: over its text, or under it where the space above, down from the window's top, is the main
// toolbar's. A table's goes under it, where `editor-content` keeps its room, so that it covers no line of the text, or
// beside it, and else at the window's end over its rows (`overRows`). Each hides while what it's for is scrolled away,
// and would otherwise follow it over the page's header, whose height the document's scroll padding holds.
export function floatingOptions(editor: Editor, field: () => HTMLElement | null | undefined, node: string) {
    const isTable = node === 'table';
    const edges = () => {
        const box = field();
        const toolbar = box?.querySelector('[data-editor-toolbar]');
        const bar = box?.closest('form')?.querySelector('[data-sticky-action-bar]');
        const header = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) || 0;
        return {
            boundary: [],
            padding: {
                top: Math.max(header, toolbar?.getBoundingClientRect().bottom ?? 0),
                bottom:
                    Math.max(0, bar ? window.innerHeight - bar.getBoundingClientRect().top : 0) + (isTable ? ROOM : 0),
            },
        };
    };
    if (!isTable) return { placement: 'top-start' as const, offset: GAP, flip: edges, hide: edges };
    return {
        placement: 'bottom-start' as const,
        offset: GAP,
        // Beside a table that goes on past the window, `shift` keeps the toolbar in view.
        flip: () => ({
            ...edges(),
            crossAxis: false,
            fallbackPlacements: ['right-start' as const],
            fallbackStrategy: 'initialPlacement' as const,
        }),
        shift: () => ({ ...edges(), crossAxis: true, limiter: { fn: overRows(editor) } }),
        hide: edges,
    };
}

type Placed = {
    x: number;
    y: number;
    placement: string;
    rects: { reference: { y: number; height: number }; floating: { height: number } };
    elements: { reference: { getBoundingClientRect: () => { top: number } } };
};

// A table's toolbar moves with the window along the table's rows alone, and goes over the row that holds the cursor, or
// under it where that is the first, rather than on it.
function overRows(editor: Editor) {
    return ({ x, y, placement, rects, elements }: Placed) => {
        const { y: top, height } = rects.reference;
        const size = rects.floating.height;
        const isUnder = placement === 'bottom-start';
        const gap = isUnder ? GAP : 0;
        const along = Math.max(top - gap, Math.min(y, top + height - (isUnder ? 0 : size)));
        const { node } = editor.view.domAtPos(editor.state.selection.head);
        const row = (node instanceof Element ? node : node.parentElement)?.closest('tr')?.getBoundingClientRect();
        if (!isUnder || !row) return { x, y: along };
        const rowTop = row.top + top - elements.reference.getBoundingClientRect().top;
        if (along + gap >= rowTop + row.height || along + gap + size <= rowTop) return { x, y: along };
        const over = rowTop - GAP - size;
        return { x, y: over >= top ? over - gap : rowTop + row.height };
    };
}

// An address of nothing but space takes the link off.
export function setLink(editor: Editor, address: string): void {
    const chain = editor.chain().focus().extendMarkRange('link');
    const href = trim(address);
    (href === '' ? chain.unsetLink() : chain.setLink({ href })).run();
}

// Empty, it says that the image is decorative, which a screen reader skips.
function setAltText(editor: Editor, text: string): void {
    editor
        .chain()
        .focus()
        .updateAttributes('image', { alt: trim(text) })
        .run();
}

// What a tool asks for in a popover that holds one text.
export type EditorPrompt = {
    // The popover's.
    name: MessageKey;
    label: MessageKey;
    help?: MessageKey;
    placeholder?: MessageKey;
    type: 'text' | 'url';
    // The button that empties a text that is there.
    remove?: MessageKey;
    read: (editor: Editor) => string;
    write: (editor: Editor, text: string) => void;
};

const attribute = (editor: Editor, node: string, name: string) =>
    (editor.getAttributes(node)[name] as string | null | undefined) ?? '';

export const LINK_PROMPT: EditorPrompt = {
    name: 'forms.fields.editor.link',
    label: 'forms.fields.editor.link_url',
    placeholder: 'forms.fields.editor.link_placeholder',
    type: 'url',
    remove: 'forms.fields.editor.unlink',
    read: (editor) => attribute(editor, 'link', 'href'),
    write: setLink,
};

export const ALT_TEXT_PROMPT: EditorPrompt = {
    name: 'forms.fields.editor.alt_text',
    label: 'forms.fields.editor.alt_text',
    help: 'forms.fields.editor.alt_text_help',
    type: 'text',
    read: (editor) => attribute(editor, 'image', 'alt'),
    write: setAltText,
};

// An image's toolbar shows without tools of the schema's, for its alternative text and its caption.
export function floatingToolbars(
    toolbars: Record<string, RichEditorTool[]> | null | undefined,
): Record<string, RichEditorTool[]> {
    return { image: [], ...toolbars };
}

export function insertMergeTag(editor: Editor, tag: MergeTag): void {
    editor
        .chain()
        .focus()
        .insertContent([
            { type: 'mergeTag', attrs: { id: tag.name, label: tag.label } },
            { type: 'text', text: ' ' },
        ])
        .run();
}
