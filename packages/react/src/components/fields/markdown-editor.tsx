import {
    isBlankText,
    type FieldProps,
    type MarkdownEditor,
    type MarkdownEditorTool,
    type MessageKey,
    type UploadTarget,
} from '@halogenhq/core';
import { renderMarkdown } from '@halogenhq/core/markdown';
import { holdPlace, markdownEdit, type Edit } from '@halogenhq/core/markdown-edit';
import { markdownImage, withImageSources } from '@halogenhq/core/rich-content';
import { matchesShortcut } from '@ui-sdk/core';
import { createFileInputController } from '@ui-sdk/react/file-input';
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
import { AttachmentStatus } from '@/components/fields/attachment-status';
import { AttachmentZone } from '@/components/fields/attachment-zone';
import { EditorToolbar, ToolButton } from '@/components/fields/editor-toolbar';
import { useAttachments } from '@/components/fields/use-attachments';
import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslator } from '@/lib/i18n';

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
    const t = useTranslator();
    const text = value == null ? '' : String(value);
    const locked = disabled || !!readOnly;
    const [tab, setTab] = useState('write');
    const textarea = useRef<HTMLTextAreaElement>(null);
    const [picker] = useState(createFileInputController);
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
            picker.open();
            return;
        }
        element.focus();
        if (tool === 'undo' || tool === 'redo') {
            document.execCommand?.(tool);
            return;
        }
        edit(element, markdownEdit(element.value, element.selectionStart, element.selectionEnd, tool));
    };

    const { attach, refuse, uploading, failure } = useAttachments(
        { target, field: path ?? name, maxSize: component.fileAttachmentsMaxSize, trackUpload },
        (dropped) => {
            const element = textarea.current;
            if (!element) return;
            const place = holdPlace(element, dropped);
            return {
                insert: (token, file) => {
                    previews.set(token, URL.createObjectURL(file));
                    if (!element.isConnected) return;
                    // The user may have moved on to another field while the image uploaded.
                    const { activeElement: focused, body } = document;
                    if (focused === body || element.closest('[data-slot=input-group]')?.contains(focused)) {
                        element.focus();
                    }
                    edit(element, place.edit(markdownImage(file.name, token)));
                },
                release: place.release,
            };
        },
    );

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
            <AttachmentZone
                id={id}
                types={component.fileAttachmentsAcceptedFileTypes}
                disabled={locked || !target || !component.toolbarButtons.flat().includes('attachFiles')}
                controller={picker}
                onFiles={(files, dropped) => void attach(files, dropped)}
                onRefuse={refuse}
            >
                <InputGroup className="h-auto group-data-dragging/attachments:bg-muted">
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
            </AttachmentZone>
            <AttachmentStatus uploading={uploading} failure={failure} />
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
