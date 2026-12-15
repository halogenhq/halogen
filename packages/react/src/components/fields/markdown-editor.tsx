import DOMPurify from 'dompurify';
import {
    isBlankText,
    errorId,
    proseClass,
    type FieldProps,
    type MarkdownEditor,
    type MarkdownEditorTool,
    type MessageKey,
    type UploadTarget,
} from '@halogenhq/core';
import { markdownImage, withImageSources } from '@halogenhq/core/rich-content';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
import { usePage } from '@inertiajs/react';
import { matchesShortcut } from '@ui-sdk/core';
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
} from 'lucide-react';
import { marked } from 'marked';
import { useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { EditorToolbar, ToolButton } from '@/components/fields/editor-toolbar';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Textarea } from '@/components/ui/textarea';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** A change to the text: `insert` replaces `from..to`, then the selection is `select`. */
export type Edit = { from: number; to: number; insert: string; select: [number, number] };

/** A tool that edits the text, as the others, undo and redo, run the textarea's own, and attaching opens a picker. */
type MarkdownTool = Exclude<MarkdownEditorTool, 'undo' | 'redo' | 'attachFiles'>;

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
    attachFiles: { icon: ImagePlusIcon, label: 'forms.fields.editor.attach_files' },
    undo: { icon: Undo2Icon, label: 'forms.fields.editor.undo' },
    redo: { icon: Redo2Icon, label: 'forms.fields.editor.redo' },
};

type Props = FieldProps<MarkdownEditor> & {
    /** What an attached image uploads for, which its token binds to. Without it, the editor attaches no image. */
    target?: UploadTarget;
    /** The field's path, which the upload names: its name, or in a repeater's items, as `notes.body`. */
    path?: string;
    /** Counts an upload as pending in the form store, until the returned function ends it. */
    trackUpload?: () => () => void;
};

/** The previews of the images this page attached, by token, which outlive the editor, as a tab that hides it unmounts it. */
const previews = new Map<string, string>();

/**
 * A Markdown editor: a textarea whose toolbar inserts Markdown around the selection, and a preview tab. Its value is
 * the Markdown as written, or `null` when it is empty and the column takes it. The preview renders it with marked and
 * sanitizes the HTML with DOMPurify, since the server stores it as written. Attaching an image uploads it to
 * `{panel}/uploads` as a file upload's file, then inserts it as `![name](token)`, which the preview shows from the
 * file and the save turns into the image's URL; the form doesn't save while it uploads.
 */
export function MarkdownEditorField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled, target, path, trackUpload } =
        props;
    const { name, label, required, placeholder, maxLength, minLength, readOnly, nullable } = component;
    const { panel } = usePage().props;
    const t = useTranslator();
    const text = value == null ? '' : String(value);
    const locked = disabled || !!readOnly;
    const [tab, setTab] = useState('write');
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();
    const textarea = useRef<HTMLTextAreaElement>(null);
    const picker = useRef<HTMLInputElement>(null);
    const write = (next: string) => onChange(nullable && next === '' ? null : next);

    /** Replaces `from..to` with `insert`, then selects `select`, as typing would. */
    const edit = (element: HTMLTextAreaElement, { from, to, insert, select }: Edit) => {
        element.setSelectionRange(from, to);
        // Typing the change keeps it on the textarea's own undo stack, and fires its input event.
        if (!document.execCommand?.(insert === '' ? 'delete' : 'insertText', false, insert)) {
            element.setRangeText(insert, from, to);
            write(element.value);
        }
        element.setSelectionRange(...select);
    };

    const run = (tool: MarkdownEditorTool) => {
        const element = textarea.current;
        if (!element) return;
        if (tool === 'attachFiles') {
            picker.current?.click();
            return;
        }
        element.focus();
        if (tool === 'undo' || tool === 'redo') {
            document.execCommand?.(tool);
            return;
        }
        edit(element, markdownEdit(element.value, element.selectionStart, element.selectionEnd, tool));
    };

    const attach = async (files: FileList | null) => {
        if (!target) return;
        setFailure(undefined);
        for (const file of Array.from(files ?? [])) {
            const maxSize = component.fileAttachmentsMaxSize;
            if (maxSize != null && file.size > maxSize * 1024) {
                setFailure(t('forms.fields.file_upload.too_large', { size: maxSize }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                const token = await uploadFile({ panelPath: panel.path, target, field: path ?? name, file });
                previews.set(token, URL.createObjectURL(file));
                const element = textarea.current;
                if (element) {
                    element.focus();
                    const at = element.selectionEnd;
                    const insert = `${at > 0 && element.value[at - 1] !== '\n' ? '\n' : ''}${markdownImage(file.name, token)}\n`;
                    edit(element, { from: at, to: at, insert, select: [at + insert.length, at + insert.length] });
                }
            } catch (failure) {
                setFailure(uploadError(failure) ?? t('forms.fields.file_upload.failed'));
            } finally {
                setUploading((count) => count - 1);
                end?.();
            }
        }
    };

    const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
        const tool = component.toolbarButtons.flat().find((tool) => {
            const key = tools[tool].key;
            return key !== undefined && matchesShortcut(event.nativeEvent, `mod+${key}`);
        });
        if (!tool) return;
        event.preventDefault();
        run(tool);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Tabs
                value={tab}
                onValueChange={(next) => next !== null && setTab(next)}
                className={cn(
                    'gap-0 overflow-hidden rounded-lg border border-input bg-transparent shadow-xs transition-(--control-transition) focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
                    error && 'border-destructive ring-3 ring-destructive/20 dark:ring-destructive/40',
                    controlState({ readOnly, disabled }),
                )}
            >
                <TabsList variant="line" className="h-9 w-full justify-start border-b border-border px-1">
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
                            renderTool={(tool) => {
                                if (tool === 'attachFiles' && !target) return null;
                                const { icon: ToolIcon, label: toolLabel } = tools[tool];
                                return (
                                    <ToolButton key={tool} label={t(toolLabel)} onClick={() => run(tool)}>
                                        <ToolIcon aria-hidden="true" />
                                    </ToolButton>
                                );
                            }}
                        />
                    )}
                    <Textarea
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
                        // The editor's frame draws the field's border and rings around its tabs, toolbar and text.
                        className={cn(
                            'block min-h-40 resize-y rounded-none border-0 bg-transparent px-3 py-2 font-mono text-sm focus-visible:ring-0 aria-invalid:ring-0 disabled:bg-transparent md:text-sm dark:bg-transparent dark:disabled:bg-transparent',
                            groupControlState({ disabled }),
                        )}
                        style={{
                            minHeight: component.minHeight ?? undefined,
                            maxHeight: component.maxHeight ?? undefined,
                        }}
                    />
                </TabsContent>
                <TabsContent
                    value="preview"
                    className="min-h-40 overflow-y-auto px-3 py-2"
                    style={{ minHeight: component.minHeight ?? undefined, maxHeight: component.maxHeight ?? undefined }}
                >
                    {tab === 'preview' && <Preview markdown={text} />}
                </TabsContent>
            </Tabs>
            {target && (
                <input
                    ref={picker}
                    type="file"
                    hidden
                    tabIndex={-1}
                    multiple
                    accept={component.fileAttachmentsAcceptedFileTypes?.join(',') || 'image/*'}
                    onChange={(event) => {
                        void attach(event.target.files);
                        event.target.value = '';
                    }}
                />
            )}
            {uploading > 0 && (
                <p role="status" className="text-sm text-muted-foreground">
                    {t('forms.fields.editor.uploading')}
                </p>
            )}
            {failure && (
                <p role="alert" className="text-sm text-destructive">
                    {failure}
                </p>
            )}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/**
 * The Markdown rendered with GitHub's flavour, and sanitized, since it may hold any HTML. An image this page attached
 * shows from its file, whose local URL goes in after the sanitizer, which drops such URLs.
 */
function Preview({ markdown }: { markdown: string }) {
    const t = useTranslator();
    const html = useMemo(() => withImageSources(renderMarkdown(markdown), previews), [markdown]);
    if (isBlankText(markdown)) {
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
