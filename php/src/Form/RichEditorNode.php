<?php

declare(strict_types=1);

namespace Halogen\Form;

/** What a floating toolbar of a rich editor shows beside. */
enum RichEditorNode: string
{
    case Paragraph = 'paragraph';
    case Heading = 'heading';
    case Lead = 'lead';
    case Blockquote = 'blockquote';
    case CodeBlock = 'codeBlock';
    case BulletList = 'bulletList';
    case OrderedList = 'orderedList';
    case Image = 'image';
    case Details = 'details';
    case Table = 'table';
    case Grid = 'grid';
}
