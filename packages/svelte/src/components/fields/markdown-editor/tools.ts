import type { MarkdownEditorTool, MessageKey } from '@halogenhq/core';
import type { LucideIcon } from '@lucide/svelte';
import BoldIcon from '@lucide/svelte/icons/bold';
import CodeXmlIcon from '@lucide/svelte/icons/code-xml';
import HeadingIcon from '@lucide/svelte/icons/heading';
import ImagePlusIcon from '@lucide/svelte/icons/image-plus';
import ItalicIcon from '@lucide/svelte/icons/italic';
import LinkIcon from '@lucide/svelte/icons/link';
import ListIcon from '@lucide/svelte/icons/list';
import ListOrderedIcon from '@lucide/svelte/icons/list-ordered';
import Redo2Icon from '@lucide/svelte/icons/redo-2';
import StrikethroughIcon from '@lucide/svelte/icons/strikethrough';
import TableIcon from '@lucide/svelte/icons/table';
import TextQuoteIcon from '@lucide/svelte/icons/text-quote';
import Undo2Icon from '@lucide/svelte/icons/undo-2';

type Tool = { icon: LucideIcon; label: MessageKey; keys?: string };

export const TOOLS: Record<MarkdownEditorTool, Tool> = {
    bold: { icon: BoldIcon, label: 'forms.fields.editor.bold', keys: 'mod+b' },
    italic: { icon: ItalicIcon, label: 'forms.fields.editor.italic', keys: 'mod+i' },
    strike: { icon: StrikethroughIcon, label: 'forms.fields.editor.strike' },
    link: { icon: LinkIcon, label: 'forms.fields.editor.link', keys: 'mod+k' },
    heading: { icon: HeadingIcon, label: 'forms.fields.editor.heading' },
    blockquote: { icon: TextQuoteIcon, label: 'forms.fields.editor.blockquote' },
    codeBlock: { icon: CodeXmlIcon, label: 'forms.fields.editor.code_block' },
    bulletList: { icon: ListIcon, label: 'forms.fields.editor.bullet_list' },
    orderedList: { icon: ListOrderedIcon, label: 'forms.fields.editor.ordered_list' },
    table: { icon: TableIcon, label: 'forms.fields.editor.table' },
    attachFiles: { icon: ImagePlusIcon, label: 'forms.fields.editor.attach_files' },
    undo: { icon: Undo2Icon, label: 'forms.fields.editor.undo', keys: 'mod+z' },
    redo: { icon: Redo2Icon, label: 'forms.fields.editor.redo', keys: 'mod+shift+z' },
};
