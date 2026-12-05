import DOMPurify from 'dompurify';
import {
    BoldIcon,
    CodeXmlIcon,
    HeadingIcon,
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
} from 'lucide-react';
import { marked } from 'marked';
import { cn } from 'cn';
import { useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { EditorToolbar, ToolButton } from '@/components/fields/editor-toolbar';
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator, type MessageKey } from '@/lib/i18n';
import { proseClass } from '@/lib/prose';
import type { FieldProps, MarkdownEditor, MarkdownEditorTool } from '@/types';

/** A change to the text: `insert` replaces `from..to`, then the selection is `select`. */
export type Edit = { from: number; to: number; insert: string; select: [number, number] };

/** A tool that edits the text, as the others, undo and redo, run the textarea's own. */
type MarkdownTool = Exclude<MarkdownEditorTool, 'undo' | 'redo'>;

type Tool = { icon: LucideIcon; label: MessageKey; key?: string };

const tools: Record<MarkdownEditorTool, Tool> = {
    bold: { icon: BoldIcon, label: 'forms.fields.editor.bold', key: 'b' },
    italic: { icon: ItalicIcon, label: 'forms.fields.editor.italic', key: 'i' },
    strike: { icon: StrikethroughIcon, label: 'forms.fields.editor.strike' },
    link: { icon: LinkIcon, label: 'forms.fields.editor.link', key: 'k' },
    heading: { icon: HeadingIcon, label: 'forms.fields.editor.heading' },
    blockquote: { icon: TextQuoteIcon, label: 'forms.fields.editor.blockquote' },
    codeBlock: { icon: CodeXmlIcon, label: 'forms.fields.editor.code_block' },
    bulletList: { icon: ListIcon, label: 'forms.fields.editor.bullet_list' },
    orderedList: { icon: ListOrderedIcon, label: 'forms.fields.editor.ordered_list' },
    table: { icon: TableIcon, label: 'forms.fields.editor.table' },
    undo: { icon: Undo2Icon, label: 'forms.fields.editor.undo' },
    redo: { icon: Redo2Icon, label: 'forms.fields.editor.redo' },
};

/**
 * A Markdown editor: a textarea whose toolbar inserts Markdown around the selection, and a preview tab. Its value is
 * the Markdown as written, or `null` when it is empty and the column takes it. The preview renders it with marked and
 * sanitizes the HTML with DOMPurify, since the server stores it as written.
 */
export function MarkdownEditorField(props: FieldProps<MarkdownEditor>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, placeholder, helperText, maxLength, minLength, readOnly, nullable } = component;
    const t = useTranslator();
    const text = value == null ? '' : String(value);
    const locked = disabled || !!readOnly;
    const [tab, setTab] = useState('write');
    const textarea = useRef<HTMLTextAreaElement>(null);
    const write = (next: string) => onChange(nullable && next === '' ? null : next);

    const run = (tool: MarkdownEditorTool) => {
        const element = textarea.current;
        if (!element) return;
        element.focus();
        if (tool === 'undo' || tool === 'redo') {
            document.execCommand?.(tool);
            return;
        }
        const { from, to, insert, select } = markdownEdit(
            element.value,
            element.selectionStart,
            element.selectionEnd,
            tool,
        );
        element.setSelectionRange(from, to);
        // Typing the change keeps it on the textarea's own undo stack, and fires its input event.
        if (!document.execCommand?.(insert === '' ? 'delete' : 'insertText', false, insert)) {
            element.setRangeText(insert, from, to);
            write(element.value);
        }
        element.setSelectionRange(...select);
    };

    const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
        if (!(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return;
        const tool = component.toolbarButtons.flat().find((tool) => tools[tool].key === event.key.toLowerCase());
        if (!tool) return;
        event.preventDefault();
        run(tool);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Tabs
                value={tab}
                onValueChange={(next) => setTab(String(next))}
                className={cn(
                    'gap-0 overflow-hidden rounded-lg border border-input-border bg-transparent shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50 dark:bg-input',
                    error && 'border-destructive ring-destructive/20 dark:ring-destructive/40',
                    disabled && 'opacity-50',
                )}
            >
                <TabsList
                    variant="line"
                    className="h-9 w-full justify-start rounded-none border-b border-input-border px-1"
                >
                    <TabsTrigger value="write" className="flex-none px-2">
                        {t('forms.fields.editor.write')}
                    </TabsTrigger>
                    <TabsTrigger value="preview" className="flex-none px-2">
                        {t('forms.fields.editor.preview')}
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="write" keepMounted>
                    {!locked && (
                        <EditorToolbar
                            groups={component.toolbarButtons}
                            label={t('forms.fields.editor.toolbar', { label })}
                            renderTool={(tool, button) => {
                                const { icon: ToolIcon, label: toolLabel } = tools[tool];
                                return (
                                    <ToolButton key={tool} {...button} label={t(toolLabel)} onClick={() => run(tool)}>
                                        <ToolIcon aria-hidden="true" />
                                    </ToolButton>
                                );
                            }}
                        />
                    )}
                    <textarea
                        ref={textarea}
                        id={id}
                        name={name}
                        required={required}
                        disabled={disabled}
                        readOnly={readOnly ?? undefined}
                        placeholder={placeholder ?? undefined}
                        maxLength={maxLength ?? undefined}
                        minLength={minLength ?? undefined}
                        value={text}
                        onChange={(event) => write(event.target.value)}
                        onKeyDown={onKeyDown}
                        onBlur={onBlur}
                        aria-invalid={!!error}
                        aria-describedby={ariaDescribedBy}
                        spellCheck
                        className="block min-h-40 w-full resize-y bg-transparent px-3 py-2 font-mono text-sm outline-none field-sizing-content placeholder:text-muted-foreground"
                    />
                </TabsContent>
                <TabsContent value="preview" className="min-h-40 px-3 py-2">
                    {tab === 'preview' && <Preview markdown={text} />}
                </TabsContent>
            </Tabs>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** The Markdown rendered with GitHub's flavour, and sanitized, since it may hold any HTML. */
function Preview({ markdown }: { markdown: string }) {
    const t = useTranslator();
    const html = useMemo(() => renderMarkdown(markdown), [markdown]);
    if (markdown.trim() === '') {
        return <p className="text-sm text-muted-foreground">{t('forms.fields.editor.nothing_to_preview')}</p>;
    }
    return <div className={proseClass} dangerouslySetInnerHTML={{ __html: html }} />;
}

export function renderMarkdown(markdown: string): string {
    return DOMPurify.sanitize(marked.parse(markdown, { async: false, gfm: true }));
}

/**
 * The edit that `tool` makes to `text` with `start..end` selected: a mark wraps the selection, or unwraps it when it
 * is wrapped already; a block prefixes or unprefixes each line it covers; a code block fences the lines; a table goes
 * in on lines of its own.
 */
export function markdownEdit(text: string, start: number, end: number, tool: MarkdownTool): Edit {
    switch (tool) {
        case 'bold':
            return wrap(text, start, end, '**');
        case 'italic':
            return wrap(text, start, end, '_');
        case 'strike':
            return wrap(text, start, end, '~~');
        case 'link': {
            const selected = text.slice(start, end);
            const insert = `[${selected}]()`;
            // With a selection, the cursor goes where the address is typed; without one, where the text is.
            const cursor = selected === '' ? start + 1 : start + insert.length - 1;
            return { from: start, to: end, insert, select: [cursor, cursor] };
        }
        case 'heading':
            return prefixLines(text, start, end, () => '## ', /^#{1,6} /);
        case 'blockquote':
            return prefixLines(text, start, end, () => '> ', /^> ?/);
        case 'bulletList':
            return prefixLines(text, start, end, () => '- ', /^[-*+] /);
        case 'orderedList':
            return prefixLines(text, start, end, (index) => `${index + 1}. `, /^\d+\. /);
        case 'codeBlock': {
            const [from, to] = lineRange(text, start, end);
            const body = text.slice(from, to);
            const insert = `${from > 0 && text[from - 1] !== '\n' ? '\n' : ''}\`\`\`\n${body}\n\`\`\``;
            const cursor = from + insert.length - 4;
            return { from, to, insert, select: body === '' ? [cursor, cursor] : [from + 4, cursor] };
        }
        case 'table': {
            const before =
                start === 0
                    ? ''
                    : text.slice(0, start).endsWith('\n\n')
                      ? ''
                      : text[start - 1] === '\n'
                        ? '\n'
                        : '\n\n';
            const insert = `${before}|  |  |\n| --- | --- |\n|  |  |\n`;
            const cursor = start + before.length + 2;
            return { from: start, to: end, insert, select: [cursor, cursor] };
        }
    }
}

function wrap(text: string, start: number, end: number, mark: string): Edit {
    const size = mark.length;
    if (text.slice(start - size, start) === mark && text.slice(end, end + size) === mark) {
        const inner = text.slice(start, end);
        return { from: start - size, to: end + size, insert: inner, select: [start - size, end - size] };
    }
    const inner = text.slice(start, end);
    return { from: start, to: end, insert: `${mark}${inner}${mark}`, select: [start + size, end + size] };
}

/** Prefixes each line of the selection, or when every one has the prefix, takes it off them. */
function prefixLines(
    text: string,
    start: number,
    end: number,
    prefix: (index: number) => string,
    existing: RegExp,
): Edit {
    const [from, to] = lineRange(text, start, end);
    const lines = text.slice(from, to).split('\n');
    const insert = lines.every((line) => existing.test(line))
        ? lines.map((line) => line.replace(existing, '')).join('\n')
        : lines.map((line, index) => prefix(index) + line.replace(existing, '')).join('\n');
    return {
        from,
        to,
        insert,
        select: start === end ? [from + insert.length, from + insert.length] : [from, from + insert.length],
    };
}

/** The start of the line where the selection starts and the end of the line where it ends. */
function lineRange(text: string, start: number, end: number): [number, number] {
    const lineEnd = text.indexOf('\n', end);
    return [text.lastIndexOf('\n', start - 1) + 1, lineEnd === -1 ? text.length : lineEnd];
}
