import {
    isBlankText,
    type FieldProps,
    type MarkdownEditor,
    type MarkdownEditorTool,
    type MessageKey,
    type UploadTarget,
    formatKilobytes,
} from '@halogenhq/core';
import { renderMarkdown } from '@halogenhq/core/markdown';
import { markdownEdit, type Edit } from '@halogenhq/core/markdown-edit';
import { markdownImage, withImageSources } from '@halogenhq/core/rich-content';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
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
import { useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { EditorToolbar, ToolButton } from '@/components/fields/editor-toolbar';
import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// As high as its row, so that the selected tab's bar lies on the row's rule.
const TAB = 'h-full focus-visible:ring-inset group-data-horizontal/tabs:after:-bottom-px';

type Tool = { icon: LucideIcon; label: MessageKey; keys?: string };

const tools: Record<MarkdownEditorTool, Tool> = {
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

type Props = FieldProps<MarkdownEditor> & {
    // An attached image's token binds to it. Without it, the editor attaches no image.
    target?: UploadTarget;
    // The field's name, or in a repeater's items, as `notes.body`.
    path?: string;
    // The form doesn't save until the returned function ends the upload.
    trackUpload?: () => () => void;
};

// By token. They outlive the editor, as a tab that hides it unmounts it.
const previews = new Map<string, string>();

// The server stores the Markdown as written, so the preview sanitizes its HTML. An attached image uploads to
// `{panel}/uploads`, then goes in as `![name](token)`, which the save turns into the image's URL.
export function MarkdownEditorField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled, target, path, trackUpload } =
        props;
    const { name, label, required, placeholder, maxLength, minLength, readOnly, nullable } = component;
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const text = value == null ? '' : String(value);
    const locked = disabled || !!readOnly;
    const [tab, setTab] = useState('write');
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();
    const textarea = useRef<HTMLTextAreaElement>(null);
    const picker = useRef<HTMLInputElement>(null);
    const write = (next: string) => onChange(nullable && next === '' ? null : next);

    // As typing would.
    const edit = (element: HTMLTextAreaElement, { from, to, insert, select }: Edit) => {
        element.setSelectionRange(from, to);
        // Typing the change keeps it on the undo stack of the textarea, which must have the focus.
        const command = insert === '' ? 'delete' : 'insertText';
        if (document.activeElement !== element || !document.execCommand?.(command, false, insert)) {
            element.setRangeText(insert, from, to);
            element.dispatchEvent(new InputEvent('input', { bubbles: true }));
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
                setFailure(t('forms.fields.file_upload.too_large', { size: formatKilobytes(maxSize, locale) }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                const token = await uploadFile({ panelPath: panel.path, target, field: path ?? name, file });
                previews.set(token, URL.createObjectURL(file));
                const element = textarea.current;
                if (element) {
                    // The user may have moved on to another field while the image uploaded.
                    const { activeElement: focused, body } = document;
                    if (focused === body || element.closest('[data-slot=input-group]')?.contains(focused))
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
            const { keys } = tools[tool];
            // The textarea undoes and redoes by itself.
            return keys && tool !== 'undo' && tool !== 'redo' && matchesShortcut(event.nativeEvent, keys);
        });
        if (!tool) return;
        event.preventDefault();
        run(tool);
    };

    return (
        <>
            <InputGroup className="h-auto">
                <Tabs value={tab} onValueChange={(next) => next !== null && setTab(next)} className="w-full gap-0">
                    <InputGroupAddon align="block-start" className="border-b py-0!">
                        <TabsList variant="line" className="p-0 group-data-horizontal/tabs:h-12">
                            <TabsTrigger value="write" className={TAB}>
                                {t('forms.fields.editor.write')}
                            </TabsTrigger>
                            <TabsTrigger value="preview" className={TAB}>
                                {t('forms.fields.editor.preview')}
                            </TabsTrigger>
                        </TabsList>
                    </InputGroupAddon>
                    <TabsContent value="write" keepMounted>
                        {!locked && (
                            <InputGroupAddon align="block-start" className="border-b">
                                <EditorToolbar
                                    groups={component.toolbarButtons}
                                    label={t('forms.fields.editor.toolbar', { label })}
                                    renderTool={(tool) => {
                                        if (tool === 'attachFiles' && !target) return null;
                                        const { icon: ToolIcon, label: toolLabel, keys } = tools[tool];
                                        return (
                                            <ToolButton
                                                key={tool}
                                                label={t(toolLabel)}
                                                keys={keys}
                                                onClick={() => run(tool)}
                                            >
                                                <ToolIcon aria-hidden="true" />
                                            </ToolButton>
                                        );
                                    }}
                                />
                            </InputGroupAddon>
                        )}
                        <InputGroupTextarea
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
                            className="block min-h-(--editor-min-height) w-full resize-y font-mono"
                            style={{
                                minHeight: component.minHeight ?? undefined,
                                maxHeight: component.maxHeight ?? undefined,
                            }}
                        />
                    </TabsContent>
                    <TabsContent
                        value="preview"
                        className="min-h-(--editor-min-height) overflow-y-auto px-2.5 py-2"
                        style={{
                            minHeight: component.minHeight ?? undefined,
                            maxHeight: component.maxHeight ?? undefined,
                        }}
                    >
                        {tab === 'preview' && <Preview markdown={text} />}
                    </TabsContent>
                </Tabs>
            </InputGroup>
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
        </>
    );
}

// An image that this page attached shows from its file, whose local URL goes in after the sanitizer, which drops such
// URLs.
function Preview({ markdown }: { markdown: string }) {
    const t = useTranslator();
    const html = useMemo(() => withImageSources(renderMarkdown(markdown), previews), [markdown]);
    if (isBlankText(markdown)) {
        return <p className="text-sm text-muted-foreground">{t('forms.fields.editor.nothing_to_preview')}</p>;
    }
    return <div className="rich-content" dangerouslySetInnerHTML={{ __html: html }} />;
}
