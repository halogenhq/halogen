import type { MessageKey, RichEditorTool } from '@halogenhq/core';
import type { Editor } from '@tiptap/core';
import {
    ALargeSmallIcon,
    BetweenHorizontalEndIcon,
    BetweenHorizontalStartIcon,
    BetweenVerticalEndIcon,
    BetweenVerticalStartIcon,
    BlocksIcon,
    BoldIcon,
    BracesIcon,
    CodeIcon,
    CodeXmlIcon,
    Columns2Icon,
    Grid2x2XIcon,
    Heading1Icon,
    Heading2Icon,
    Heading3Icon,
    Heading4Icon,
    Heading5Icon,
    Heading6Icon,
    HighlighterIcon,
    ImagePlusIcon,
    ItalicIcon,
    LetterTextIcon,
    LinkIcon,
    ListCollapseIcon,
    ListIcon,
    ListOrderedIcon,
    MinusIcon,
    PaletteIcon,
    PanelTopIcon,
    PilcrowIcon,
    Redo2Icon,
    RemoveFormattingIcon,
    SquareAxisVerticalIcon,
    StrikethroughIcon,
    SubscriptIcon,
    SuperscriptIcon,
    TableCellsMergeIcon,
    TableCellsSplitIcon,
    TableColumnsSplitIcon,
    TableIcon,
    TableRowsSplitIcon,
    TextAlignCenterIcon,
    TextAlignEndIcon,
    TextAlignJustifyIcon,
    TextAlignStartIcon,
    TextQuoteIcon,
    Trash2Icon,
    UnderlineIcon,
    Undo2Icon,
    type LucideIcon,
} from 'lucide-react';
import { isIn } from './extensions';

// The link, the attachments, the text color, the custom blocks and the merge tags open a control of their own, so they
// have no `run`.
export type Tool = {
    icon: LucideIcon;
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

export const TOOLS: Record<RichEditorTool, Tool> = {
    bold: {
        icon: BoldIcon,
        label: 'forms.fields.editor.bold',
        keys: 'mod+b',
        run: (editor) => focus(editor).toggleBold().run(),
        isActive: (editor) => editor.isActive('bold'),
    },
    italic: {
        icon: ItalicIcon,
        label: 'forms.fields.editor.italic',
        keys: 'mod+i',
        run: (editor) => focus(editor).toggleItalic().run(),
        isActive: (editor) => editor.isActive('italic'),
    },
    underline: {
        icon: UnderlineIcon,
        label: 'forms.fields.editor.underline',
        keys: 'mod+u',
        run: (editor) => focus(editor).toggleUnderline().run(),
        isActive: (editor) => editor.isActive('underline'),
    },
    strike: {
        icon: StrikethroughIcon,
        label: 'forms.fields.editor.strike',
        keys: 'mod+shift+s',
        run: (editor) => focus(editor).toggleStrike().run(),
        isActive: (editor) => editor.isActive('strike'),
    },
    subscript: {
        icon: SubscriptIcon,
        label: 'forms.fields.editor.subscript',
        keys: 'mod+,',
        run: (editor) => focus(editor).toggleSubscript().run(),
        isActive: (editor) => editor.isActive('subscript'),
    },
    superscript: {
        icon: SuperscriptIcon,
        label: 'forms.fields.editor.superscript',
        keys: 'mod+.',
        run: (editor) => focus(editor).toggleSuperscript().run(),
        isActive: (editor) => editor.isActive('superscript'),
    },
    code: {
        icon: CodeIcon,
        label: 'forms.fields.editor.code',
        keys: 'mod+e',
        run: (editor) => focus(editor).toggleCode().run(),
        isActive: (editor) => editor.isActive('code'),
    },
    link: { icon: LinkIcon, label: 'forms.fields.editor.link', isActive: (editor) => editor.isActive('link') },
    highlight: {
        icon: HighlighterIcon,
        label: 'forms.fields.editor.highlight',
        keys: 'mod+shift+h',
        run: (editor) => focus(editor).toggleHighlight().run(),
        isActive: (editor) => editor.isActive('highlight'),
    },
    textColor: {
        icon: PaletteIcon,
        label: 'forms.fields.editor.text_color',
        isActive: (editor) => editor.isActive('textColor'),
    },
    small: {
        icon: ALargeSmallIcon,
        label: 'forms.fields.editor.small',
        run: (editor) => focus(editor).toggleSmall().run(),
        isActive: (editor) => editor.isActive('small'),
    },
    paragraph: {
        icon: PilcrowIcon,
        label: 'forms.fields.editor.paragraph',
        keys: 'mod+alt+0',
        run: (editor) => focus(editor).setParagraph().run(),
        isActive: (editor) => editor.isActive('paragraph'),
    },
    lead: {
        icon: LetterTextIcon,
        label: 'forms.fields.editor.lead',
        run: (editor) => focus(editor).toggleLead().run(),
        isActive: (editor) => editor.isActive('lead'),
    },
    h1: heading(1, Heading1Icon, 'forms.fields.editor.h1'),
    h2: heading(2, Heading2Icon, 'forms.fields.editor.h2'),
    h3: heading(3, Heading3Icon, 'forms.fields.editor.h3'),
    h4: heading(4, Heading4Icon, 'forms.fields.editor.h4'),
    h5: heading(5, Heading5Icon, 'forms.fields.editor.h5'),
    h6: heading(6, Heading6Icon, 'forms.fields.editor.h6'),
    alignStart: align('start', TextAlignStartIcon, 'forms.fields.editor.align_start'),
    alignCenter: align('center', TextAlignCenterIcon, 'forms.fields.editor.align_center', 'mod+shift+e'),
    alignEnd: align('end', TextAlignEndIcon, 'forms.fields.editor.align_end'),
    alignJustify: align('justify', TextAlignJustifyIcon, 'forms.fields.editor.align_justify', 'mod+shift+j'),
    blockquote: {
        icon: TextQuoteIcon,
        label: 'forms.fields.editor.blockquote',
        keys: 'mod+shift+b',
        run: (editor) => focus(editor).toggleBlockquote().run(),
        isActive: (editor) => editor.isActive('blockquote'),
    },
    codeBlock: {
        icon: CodeXmlIcon,
        label: 'forms.fields.editor.code_block',
        keys: 'mod+alt+c',
        run: (editor) => focus(editor).toggleCodeBlock().run(),
        isActive: (editor) => editor.isActive('codeBlock'),
    },
    bulletList: {
        icon: ListIcon,
        label: 'forms.fields.editor.bullet_list',
        keys: 'mod+shift+8',
        run: (editor) => focus(editor).toggleBulletList().run(),
        isActive: (editor) => editor.isActive('bulletList'),
    },
    orderedList: {
        icon: ListOrderedIcon,
        label: 'forms.fields.editor.ordered_list',
        keys: 'mod+shift+7',
        run: (editor) => focus(editor).toggleOrderedList().run(),
        isActive: (editor) => editor.isActive('orderedList'),
    },
    horizontalRule: {
        icon: MinusIcon,
        label: 'forms.fields.editor.horizontal_rule',
        run: (editor) => focus(editor).setHorizontalRule().run(),
    },
    details: {
        icon: ListCollapseIcon,
        label: 'forms.fields.editor.details',
        run: (editor) => focus(editor).setDetails().run(),
        isActive: (editor) => editor.isActive('details'),
    },
    table: {
        icon: TableIcon,
        label: 'forms.fields.editor.table',
        run: (editor) => focus(editor).insertTable({ rows: 2, cols: 3, withHeaderRow: true }).run(),
        can: (editor) => !inTable(editor),
    },
    tableAddColumnBefore: inside(
        inTable,
        BetweenVerticalStartIcon,
        'forms.fields.editor.table_add_column_before',
        (editor) => focus(editor).addColumnBefore().run(),
    ),
    tableAddColumnAfter: inside(
        inTable,
        BetweenVerticalEndIcon,
        'forms.fields.editor.table_add_column_after',
        (editor) => focus(editor).addColumnAfter().run(),
    ),
    tableDeleteColumn: inside(inTable, TableColumnsSplitIcon, 'forms.fields.editor.table_delete_column', (editor) =>
        focus(editor).deleteColumn().run(),
    ),
    tableAddRowBefore: inside(
        inTable,
        BetweenHorizontalStartIcon,
        'forms.fields.editor.table_add_row_before',
        (editor) => focus(editor).addRowBefore().run(),
    ),
    tableAddRowAfter: inside(inTable, BetweenHorizontalEndIcon, 'forms.fields.editor.table_add_row_after', (editor) =>
        focus(editor).addRowAfter().run(),
    ),
    tableDeleteRow: inside(inTable, TableRowsSplitIcon, 'forms.fields.editor.table_delete_row', (editor) =>
        focus(editor).deleteRow().run(),
    ),
    tableMergeCells: inside(
        (editor) => editor.can().mergeCells(),
        TableCellsMergeIcon,
        'forms.fields.editor.table_merge_cells',
        (editor) => focus(editor).mergeCells().run(),
    ),
    tableSplitCell: inside(
        (editor) => editor.can().splitCell(),
        TableCellsSplitIcon,
        'forms.fields.editor.table_split_cell',
        (editor) => focus(editor).splitCell().run(),
    ),
    tableToggleHeaderRow: inside(inTable, PanelTopIcon, 'forms.fields.editor.table_toggle_header_row', (editor) =>
        focus(editor).toggleHeaderRow().run(),
    ),
    tableToggleHeaderCell: inside(
        inTable,
        SquareAxisVerticalIcon,
        'forms.fields.editor.table_toggle_header_cell',
        (editor) => focus(editor).toggleHeaderCell().run(),
    ),
    tableDelete: inside(inTable, Trash2Icon, 'forms.fields.editor.table_delete', (editor) =>
        focus(editor).deleteTable().run(),
    ),
    grid: {
        icon: Columns2Icon,
        label: 'forms.fields.editor.grid',
        run: (editor) => focus(editor).insertGrid().run(),
        can: (editor) => !inGrid(editor),
    },
    gridAddColumnBefore: inside(
        inGrid,
        BetweenVerticalStartIcon,
        'forms.fields.editor.grid_add_column_before',
        (editor) => focus(editor).addGridColumnBefore().run(),
    ),
    gridAddColumnAfter: inside(inGrid, BetweenVerticalEndIcon, 'forms.fields.editor.grid_add_column_after', (editor) =>
        focus(editor).addGridColumnAfter().run(),
    ),
    gridDeleteColumn: inside(inGrid, TableColumnsSplitIcon, 'forms.fields.editor.grid_delete_column', (editor) =>
        focus(editor).deleteGridColumn().run(),
    ),
    gridDelete: inside(inGrid, Grid2x2XIcon, 'forms.fields.editor.grid_delete', (editor) =>
        focus(editor).deleteGrid().run(),
    ),
    attachFiles: { icon: ImagePlusIcon, label: 'forms.fields.editor.attach_files' },
    customBlocks: { icon: BlocksIcon, label: 'forms.fields.editor.custom_blocks' },
    mergeTags: { icon: BracesIcon, label: 'forms.fields.editor.merge_tags' },
    clearFormatting: {
        icon: RemoveFormattingIcon,
        label: 'forms.fields.editor.clear_formatting',
        run: (editor) => focus(editor).unsetAllMarks().clearNodes().run(),
    },
    undo: {
        icon: Undo2Icon,
        label: 'forms.fields.editor.undo',
        keys: 'mod+z',
        run: (editor) => focus(editor).undo().run(),
        can: (editor) => editor.can().undo(),
    },
    redo: {
        icon: Redo2Icon,
        label: 'forms.fields.editor.redo',
        keys: 'mod+shift+z',
        run: (editor) => focus(editor).redo().run(),
        can: (editor) => editor.can().redo(),
    },
};

function heading(level: 1 | 2 | 3 | 4 | 5 | 6, icon: LucideIcon, label: MessageKey): Tool {
    return {
        icon,
        label,
        keys: `mod+alt+${level}`,
        run: (editor) => focus(editor).toggleHeading({ level }).run(),
        isActive: (editor) => editor.isActive('heading', { level }),
    };
}

function align(
    alignment: 'start' | 'center' | 'end' | 'justify',
    icon: LucideIcon,
    label: MessageKey,
    keys?: string,
): Tool {
    return {
        icon,
        label,
        keys,
        run: (editor) => focus(editor).setTextAlign(alignment).run(),
        isActive: (editor) => editor.isActive({ textAlign: alignment }),
    };
}

// Runs only inside a node, such as a table's.
function inside(can: (editor: Editor) => boolean, icon: LucideIcon, label: MessageKey, run: (editor: Editor) => void) {
    return { icon, label, run, can };
}

export function toolState(editor: Editor, tool: RichEditorTool) {
    const { isActive, can } = TOOLS[tool];
    return { active: isActive?.(editor) ?? false, available: can?.(editor) ?? true };
}

// By the name of a floating toolbar's node.
export const NODE_LABELS: Record<string, MessageKey> = {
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
