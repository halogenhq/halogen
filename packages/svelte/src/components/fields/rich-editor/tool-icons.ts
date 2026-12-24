import type { RichEditorTool } from '@halogenhq/core';
import type { LucideIcon } from '@lucide/svelte';
import ALargeSmallIcon from '@lucide/svelte/icons/a-large-small';
import BetweenHorizontalEndIcon from '@lucide/svelte/icons/between-horizontal-end';
import BetweenHorizontalStartIcon from '@lucide/svelte/icons/between-horizontal-start';
import BetweenVerticalEndIcon from '@lucide/svelte/icons/between-vertical-end';
import BetweenVerticalStartIcon from '@lucide/svelte/icons/between-vertical-start';
import BlocksIcon from '@lucide/svelte/icons/blocks';
import BoldIcon from '@lucide/svelte/icons/bold';
import BracesIcon from '@lucide/svelte/icons/braces';
import CodeIcon from '@lucide/svelte/icons/code';
import CodeXmlIcon from '@lucide/svelte/icons/code-xml';
import Columns2Icon from '@lucide/svelte/icons/columns-2';
import Grid2x2XIcon from '@lucide/svelte/icons/grid-2x2-x';
import Heading1Icon from '@lucide/svelte/icons/heading-1';
import Heading2Icon from '@lucide/svelte/icons/heading-2';
import Heading3Icon from '@lucide/svelte/icons/heading-3';
import Heading4Icon from '@lucide/svelte/icons/heading-4';
import Heading5Icon from '@lucide/svelte/icons/heading-5';
import Heading6Icon from '@lucide/svelte/icons/heading-6';
import HighlighterIcon from '@lucide/svelte/icons/highlighter';
import ImagePlusIcon from '@lucide/svelte/icons/image-plus';
import ItalicIcon from '@lucide/svelte/icons/italic';
import LetterTextIcon from '@lucide/svelte/icons/letter-text';
import LinkIcon from '@lucide/svelte/icons/link';
import ListCollapseIcon from '@lucide/svelte/icons/list-collapse';
import ListIcon from '@lucide/svelte/icons/list';
import ListOrderedIcon from '@lucide/svelte/icons/list-ordered';
import MinusIcon from '@lucide/svelte/icons/minus';
import PaletteIcon from '@lucide/svelte/icons/palette';
import PanelTopIcon from '@lucide/svelte/icons/panel-top';
import PilcrowIcon from '@lucide/svelte/icons/pilcrow';
import Redo2Icon from '@lucide/svelte/icons/redo-2';
import RemoveFormattingIcon from '@lucide/svelte/icons/remove-formatting';
import SquareAxisVerticalIcon from '@lucide/svelte/icons/square-axis-vertical';
import StrikethroughIcon from '@lucide/svelte/icons/strikethrough';
import SubscriptIcon from '@lucide/svelte/icons/subscript';
import SuperscriptIcon from '@lucide/svelte/icons/superscript';
import TableCellsMergeIcon from '@lucide/svelte/icons/table-cells-merge';
import TableCellsSplitIcon from '@lucide/svelte/icons/table-cells-split';
import TableColumnsSplitIcon from '@lucide/svelte/icons/table-columns-split';
import TableIcon from '@lucide/svelte/icons/table';
import TableRowsSplitIcon from '@lucide/svelte/icons/table-rows-split';
import TextAlignCenterIcon from '@lucide/svelte/icons/text-align-center';
import TextAlignEndIcon from '@lucide/svelte/icons/text-align-end';
import TextAlignJustifyIcon from '@lucide/svelte/icons/text-align-justify';
import TextAlignStartIcon from '@lucide/svelte/icons/text-align-start';
import TextQuoteIcon from '@lucide/svelte/icons/text-quote';
import Trash2Icon from '@lucide/svelte/icons/trash-2';
import UnderlineIcon from '@lucide/svelte/icons/underline';
import Undo2Icon from '@lucide/svelte/icons/undo-2';

export const TOOL_ICONS: Record<RichEditorTool, LucideIcon> = {
    bold: BoldIcon,
    italic: ItalicIcon,
    underline: UnderlineIcon,
    strike: StrikethroughIcon,
    subscript: SubscriptIcon,
    superscript: SuperscriptIcon,
    code: CodeIcon,
    link: LinkIcon,
    highlight: HighlighterIcon,
    textColor: PaletteIcon,
    small: ALargeSmallIcon,
    paragraph: PilcrowIcon,
    lead: LetterTextIcon,
    h1: Heading1Icon,
    h2: Heading2Icon,
    h3: Heading3Icon,
    h4: Heading4Icon,
    h5: Heading5Icon,
    h6: Heading6Icon,
    alignStart: TextAlignStartIcon,
    alignCenter: TextAlignCenterIcon,
    alignEnd: TextAlignEndIcon,
    alignJustify: TextAlignJustifyIcon,
    blockquote: TextQuoteIcon,
    codeBlock: CodeXmlIcon,
    bulletList: ListIcon,
    orderedList: ListOrderedIcon,
    horizontalRule: MinusIcon,
    details: ListCollapseIcon,
    table: TableIcon,
    tableAddColumnBefore: BetweenVerticalStartIcon,
    tableAddColumnAfter: BetweenVerticalEndIcon,
    tableDeleteColumn: TableColumnsSplitIcon,
    tableAddRowBefore: BetweenHorizontalStartIcon,
    tableAddRowAfter: BetweenHorizontalEndIcon,
    tableDeleteRow: TableRowsSplitIcon,
    tableMergeCells: TableCellsMergeIcon,
    tableSplitCell: TableCellsSplitIcon,
    tableToggleHeaderRow: PanelTopIcon,
    tableToggleHeaderCell: SquareAxisVerticalIcon,
    tableDelete: Trash2Icon,
    grid: Columns2Icon,
    gridAddColumnBefore: BetweenVerticalStartIcon,
    gridAddColumnAfter: BetweenVerticalEndIcon,
    gridDeleteColumn: TableColumnsSplitIcon,
    gridDelete: Grid2x2XIcon,
    attachFiles: ImagePlusIcon,
    customBlocks: BlocksIcon,
    mergeTags: BracesIcon,
    clearFormatting: RemoveFormattingIcon,
    undo: Undo2Icon,
    redo: Redo2Icon,
};
