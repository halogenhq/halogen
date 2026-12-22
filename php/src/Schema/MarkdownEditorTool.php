<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum MarkdownEditorTool: string
{
    case Bold = 'bold';
    case Italic = 'italic';
    case Strike = 'strike';
    case Link = 'link';
    case Heading = 'heading';
    case Blockquote = 'blockquote';
    case CodeBlock = 'codeBlock';
    case BulletList = 'bulletList';
    case OrderedList = 'orderedList';
    case Table = 'table';
    case AttachFiles = 'attachFiles';
    case Undo = 'undo';
    case Redo = 'redo';
}
