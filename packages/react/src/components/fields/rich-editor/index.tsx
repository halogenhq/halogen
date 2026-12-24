import {
    sameJson,
    cspNonce,
    errorId,
    type FieldProps,
    type RichEditor,
    type UploadTarget,
    formatKilobytes,
} from '@halogenhq/core';
import { editorUrl } from '@halogenhq/core/rich-content';
import {
    documentKey,
    editorAdapter,
    editorExtensions,
    editorTriggers,
    holds,
    imageSource,
    insertUpload,
    loadEditorExtensions,
    placeBlock,
    toContent,
    toolsOf,
    toValue,
    type BlockEdit,
    type CollaborationTarget,
    type EditorSettings,
} from '@halogenhq/core/rich-editor';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
import type { AnyExtension } from '@tiptap/core';
import { EditorContent, useEditor, type Editor } from '@tiptap/react';
import { createFileInputController, FileInput } from '@ui-sdk/react/file-input';
import { TriggerMenu } from '@ui-sdk/react/trigger-menu';
import { use, useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { Suspense } from '@/components/suspense';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { useLiveFields } from '@/components/presence-avatars';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';
import { CustomBlockView } from './custom-block';
import { FloatingToolbars, RichEditorToolbar } from './toolbar';
import { ToolsProvider } from './tools-context';
import { useCollaboration } from './use-collaboration';

// The modal loads the form renderer, so it loads as it first opens.
const BlockDialog = lazyExport(() => import('./block-dialog'), 'BlockDialog');

type Props = FieldProps<RichEditor> & {
    // An attachment's token binds to it. Without it, the editor attaches no file.
    target?: UploadTarget;
    // The field's name, or in a repeater's items, as `speakers.bio`.
    path?: string;
    // The record's images, by path.
    urls?: Record<string, string>;
    // The form doesn't save until the returned function ends the upload.
    trackUpload?: () => () => void;
    // The editor searches mentions and previews blocks under it.
    resourceUrl?: string;
};

// File Input holds no file of its own: each goes to the upload as it is chosen.
const NO_FILES: File[] = [];

const NO_EXTENSIONS: AnyExtension[] = [];

// The server sanitizes whatever it receives. An attached image uploads to `{panel}/uploads`, then goes in with its
// token in `data-id`. A `collaborative` editor of a record's live form edits one document with the others there, which
// saving publishes; a save settles the images attached in it, whose paths and URLs then reach every open editor. A
// read-only or disabled editor joins no document, as the server lets no one join one that they can't write.
export function RichEditorField(props: Props) {
    const { extensions } = props.component;
    const registered = extensions?.length ? use(loadEditorExtensions(extensions)) : NO_EXTENSIONS;
    return <EditorField {...props} registered={registered} />;
}

function EditorField({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
    target,
    path,
    urls,
    trackUpload,
    resourceUrl,
    registered,
}: Props & { registered: AnyExtension[] }) {
    const { name, label, placeholder, readOnly, nullable, json, toolbarButtons } = component;
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const live = useLiveFields();
    const locked = disabled || !!readOnly;
    // The value the editor wrote last, which a value from elsewhere, such as a reset, differs from.
    const written = useRef(value);
    // The editor whose shared document the form has read.
    const taken = useRef<Editor>(null);
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();
    const [picker] = useState(createFileInputController);
    const box = useRef<HTMLDivElement>(null);
    const [blockEdit, setBlockEdit] = useState<BlockEdit | null>(null);
    // The extension of the Trigger Menu's keys reads this for the editor's life.
    const menuOpen = useRef(false);
    const [isMenuOpen] = useState(() => () => menuOpen.current);

    // The URLs that show the attached images, by path or token: the record's, and this page's previews of uploads.
    const sources = useRef(urls);
    useLayoutEffect(() => {
        sources.current = urls;
    }, [urls]);
    const [source] = useState(() => (id: string) => imageSource(id, sources.current));

    // The document that the server refused to let the user join, whose field they then edit alone.
    const [refused, setRefused] = useState<string>();
    // Only a field of the form itself, not one inside a list's item, has a document of its own. It starts from the saved
    // value without the URLs that show its images, which expire while the draft lives on.
    const shared: CollaborationTarget | null =
        component.collaborative &&
        !locked &&
        live &&
        panel.broadcasting &&
        (path ?? name) === name &&
        documentKey({ record: live.record, name }) !== refused
            ? { record: live.record, name, broadcasting: panel.broadcasting, content: () => toContent(value) }
            : null;

    // Kept across renders while the settings hold: the editor compares its options on each render, and new extensions
    // would differ.
    const settings = JSON.stringify({
        placeholder: placeholder ?? '',
        linkProtocols: component.linkProtocols ?? [],
        colors: component.textColors ?? [],
        resizableImages: !!component.resizableImages,
        expand: t('forms.fields.editor.details_expand'),
        collapse: t('forms.fields.editor.details_collapse'),
        url: resourceUrl ? editorUrl(resourceUrl, name) : '',
        blocks: component.customBlocks ?? [],
        mentions: !!component.mentions,
        mergeTags: component.mergeTags ?? [],
        collaborative: !!shared,
    } satisfies EditorSettings);
    const ownExtensions = useMemo(
        () =>
            editorExtensions(JSON.parse(settings) as EditorSettings, {
                registered,
                block: CustomBlockView,
                isMenuOpen,
                edit: setBlockEdit,
                source,
            }),
        [settings, registered, isMenuOpen, source],
    );
    const collaborating = useCollaboration(shared, ownExtensions, auth.user);
    const refusal = collaborating?.refused && shared ? documentKey(shared) : undefined;
    useEffect(() => {
        if (refusal) setRefused(refusal);
    }, [refusal]);
    const bound = collaborating?.extensions;
    const extensions = useMemo(() => (bound ? [...ownExtensions, ...bound] : ownExtensions), [ownExtensions, bound]);
    // A collaborative editor waits for its document, which holds the content, or until a refusal makes it a plain one.
    const loading = !!collaborating && (!collaborating.ready || collaborating.refused);
    // A locked editor reads as text, so its box holds what it shows and keeps no room to write more.
    const size = [
        !locked && `min-height: ${component.minHeight ?? '10rem'};`,
        component.maxHeight && `max-height: ${component.maxHeight}; overflow-y: auto;`,
    ]
        .filter(Boolean)
        .join(' ');
    const editor = useEditor(
        {
            extensions,
            // TipTap's own stylesheet, which the panel's `style-src-elem` takes only with its nonce.
            injectNonce: cspNonce,
            content: collaborating ? undefined : toContent(value, urls),
            editable: !locked && !loading,
            editorProps: {
                attributes: {
                    id,
                    // The group draws the focus and the invalid ring of the control in this slot.
                    'data-slot': 'input-group-control',
                    role: 'textbox',
                    'aria-multiline': 'true',
                    'aria-label': label,
                    'aria-invalid': String(!!error),
                    ...(disabled ? { 'aria-disabled': 'true' } : readOnly ? { 'aria-readonly': 'true' } : {}),
                    ...(ariaDescribedBy ? { 'aria-describedby': ariaDescribedBy } : {}),
                    class: cn(
                        'rich-content editor-content editor-placeholder px-2.5 py-2 outline-none max-md:text-base/relaxed',
                    ),
                    style: size,
                },
            },
            onUpdate: ({ editor }) => {
                // Binding the document is an update of its own, which `takeDocument` compares with the form's value.
                if (loading || (collaborating && taken.current !== editor)) return;
                const next = toValue(editor, !!json, !!nullable);
                if (collaborating && sameJson(next, written.current)) return;
                written.current = next;
                onChange(next);
            },
            onBlur: () => onBlur?.(),
            // An editor takes extensions only when it starts, so a collaborative one starts again once they load,
            // and with it, for what its attributes say. The document keeps the content. One that the server refused
            // starts again without them, from the value.
        },
        collaborating
            ? [extensions, label, error, ariaDescribedBy, disabled]
            : refused
              ? [refused, label, error, ariaDescribedBy, disabled]
              : [],
    );
    // And until the editor in hand is the one that started with the extensions that bind it, it has no toolbar.
    const waiting = loading || (!!collaborating && editor?.options.extensions !== extensions);

    // A collaborative editor's content is the document's, which a value from elsewhere doesn't replace for everyone.
    useEffect(() => {
        if (!editor || collaborating || sameJson(value, written.current)) return;
        written.current = value;
        editor.commands.setContent(toContent(value, urls), { emitUpdate: false });
    }, [editor, collaborating, value, urls]);

    // Once the document holds the draft, the form takes what it holds, which others may have edited since the save. A
    // document that started from the form's value, or that still holds it, leaves the form as it was.
    const seeded = !!collaborating?.seeded;
    const synced = !!collaborating && !waiting;
    const takeDocument = useEffectEvent((editor: Editor) => {
        const next = toValue(editor, !!json, !!nullable);
        taken.current = editor;
        written.current = next;
        if (!seeded && !holds(editor, value)) onChange(next);
    });
    useEffect(() => {
        if (editor && synced) takeDocument(editor);
    }, [editor, synced]);

    // Without the update that TipTap emits by default, which would write the editor's reading of the value back as an
    // edit and leave a form that the user never touched unsaved.
    useEffect(() => editor?.setEditable(!locked && !waiting, false), [editor, locked, waiting]);

    const attach = async (files: File[]) => {
        if (!editor || !target) return;
        setFailure(undefined);
        for (const file of files) {
            const maxSize = component.fileAttachmentsMaxSize;
            if (maxSize != null && file.size > maxSize * 1024) {
                setFailure(t('forms.fields.file_upload.too_large', { size: formatKilobytes(maxSize, locale) }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                const token = await uploadFile({ panelPath: panel.path, target, field: path ?? name, file });
                insertUpload(editor, token, file);
            } catch (failure) {
                setFailure(uploadError(failure) ?? t('forms.fields.file_upload.failed'));
            } finally {
                setUploading((count) => count - 1);
                end?.();
            }
        }
    };

    const triggers = useMemo(
        () =>
            editorTriggers({
                url: resourceUrl ? editorUrl(resourceUrl, name) : '',
                mentions: !!component.mentions,
                mergeTags: component.mergeTags ?? [],
            }),
        [resourceUrl, name, component.mentions, component.mergeTags],
    );
    const adapter = useMemo(
        () => (editor && triggers.length > 0 ? editorAdapter(editor) : undefined),
        [editor, triggers],
    );

    const floating = component.floatingToolbars ?? {};
    const tools = [...new Set([...toolsOf(toolbarButtons), ...Object.values(floating).flat()])];

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            <FieldHeading component={component} id={id} />
            <div ref={box} data-table-toolbar={floating.table && ''} className="relative">
                <InputGroup
                    aria-disabled={disabled || undefined}
                    className={cn('h-auto flex-col items-stretch', disabled && 'opacity-50')}
                >
                    {editor && !locked && !waiting ? (
                        <ToolsProvider
                            editor={editor}
                            tools={tools}
                            colors={component.textColors ?? []}
                            onAttach={() => picker.open()}
                            blocks={component.customBlocks ?? []}
                            onInsertBlock={(block) => setBlockEdit({ block })}
                            mergeTags={component.mergeTags ?? []}
                        >
                            <RichEditorToolbar
                                groups={toolbarButtons}
                                label={t('forms.fields.editor.toolbar', { label })}
                                sticky={!component.withoutStickyToolbar}
                            />
                            <EditorContent editor={editor} />
                            <FloatingToolbars editor={editor} toolbars={floating} container={box} />
                        </ToolsProvider>
                    ) : (
                        <EditorContent editor={editor} />
                    )}
                </InputGroup>
                {adapter && !locked && (
                    <TriggerMenu
                        editor={adapter}
                        triggers={triggers}
                        onOpenChange={(open) => {
                            menuOpen.current = open;
                        }}
                    >
                        <MentionList
                            label={t('forms.fields.editor.suggestions')}
                            empty={t('forms.fields.editor.no_suggestions')}
                        />
                    </TriggerMenu>
                )}
            </div>
            {editor && blockEdit && resourceUrl && (
                <Suspense>
                    <BlockDialog
                        url={editorUrl(resourceUrl, name)}
                        resourceUrl={resourceUrl}
                        edit={blockEdit}
                        onSaved={(config) => {
                            placeBlock(editor, { id: blockEdit.block.id, config }, blockEdit.pos);
                        }}
                        onClosed={() => setBlockEdit(null)}
                    />
                </Suspense>
            )}
            <FileInput
                controller={picker}
                value={NO_FILES}
                multiple
                accept={component.fileAttachmentsAcceptedFileTypes.join(',') || 'image/*'}
                onValueChange={(_, details) => void attach(details.added)}
                onReject={(rejected) =>
                    setFailure(
                        rejected.length > 0
                            ? t('forms.fields.file_upload.wrong_type', { label: rejected[0].file.name })
                            : undefined,
                    )
                }
                announcement={() => null}
                className="hidden"
            />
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
