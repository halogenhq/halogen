<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RichEditorTool: string
{
    case Bold = 'bold';
    case Italic = 'italic';
    case Underline = 'underline';
    case Strike = 'strike';
    case Subscript = 'subscript';
    case Superscript = 'superscript';
    case Code = 'code';
    case Link = 'link';
    case Highlight = 'highlight';
    case TextColor = 'textColor';
    case Small = 'small';
    case Paragraph = 'paragraph';
    case Lead = 'lead';
    case H1 = 'h1';
    case H2 = 'h2';
    case H3 = 'h3';
    case H4 = 'h4';
    case H5 = 'h5';
    case H6 = 'h6';
    case AlignStart = 'alignStart';
    case AlignCenter = 'alignCenter';
    case AlignEnd = 'alignEnd';
    case AlignJustify = 'alignJustify';
    case Blockquote = 'blockquote';
    case CodeBlock = 'codeBlock';
    case BulletList = 'bulletList';
    case OrderedList = 'orderedList';
    case HorizontalRule = 'horizontalRule';
    case Details = 'details';
    case Table = 'table';
    case TableAddColumnBefore = 'tableAddColumnBefore';
    case TableAddColumnAfter = 'tableAddColumnAfter';
    case TableDeleteColumn = 'tableDeleteColumn';
    case TableAddRowBefore = 'tableAddRowBefore';
    case TableAddRowAfter = 'tableAddRowAfter';
    case TableDeleteRow = 'tableDeleteRow';
    case TableMergeCells = 'tableMergeCells';
    case TableSplitCell = 'tableSplitCell';
    case TableToggleHeaderRow = 'tableToggleHeaderRow';
    case TableToggleHeaderCell = 'tableToggleHeaderCell';
    case TableDelete = 'tableDelete';
    case Grid = 'grid';
    case GridAddColumnBefore = 'gridAddColumnBefore';
    case GridAddColumnAfter = 'gridAddColumnAfter';
    case GridDeleteColumn = 'gridDeleteColumn';
    case GridDelete = 'gridDelete';
    case AttachFiles = 'attachFiles';
    case CustomBlocks = 'customBlocks';
    case MergeTags = 'mergeTags';
    case ClearFormatting = 'clearFormatting';
    case Undo = 'undo';
    case Redo = 'redo';
}
