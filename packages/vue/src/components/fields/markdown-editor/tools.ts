import type { MarkdownEditorTool, MessageKey } from '@halogenhq/core';
import {
    BoldIcon,
    CodeXmlIcon,
    HeadingIcon,
    ImagePlusIcon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    Redo2Icon,
    StrikethroughIcon,
    TableIcon,
    TextQuoteIcon,
    Undo2Icon,
    type LucideIcon,
} from '@lucide/vue';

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
