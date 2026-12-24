import {
    isObject,
    sameJson,
    cspNonce,
    errorId,
    type FieldProps,
    type MergeTag,
    type RichEditor,
    type RichEditorBlock,
    type TextColor,
    type UploadTarget,
    formatKilobytes,
} from '@halogenhq/core';
import { registeredEditorExtensions } from '@halogenhq/core/registry';
import { editorUrl } from '@halogenhq/core/rich-content';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
import type { FormDataConvertible } from '@inertiajs/core';
import { createDocument, type AnyExtension } from '@tiptap/core';
import { Details, DetailsContent, DetailsSummary } from '@tiptap/extension-details';
import Highlight from '@tiptap/extension-highlight';
import Subscript from '@tiptap/extension-subscript';
import Superscript from '@tiptap/extension-superscript';
import { TableKit } from '@tiptap/extension-table';
import TextAlign from '@tiptap/extension-text-align';
import { Placeholder } from '@tiptap/extensions';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { EditorContent, useEditor, type Editor, type JSONContent } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { createFileInputController, FileInput } from '@ui-sdk/react/file-input';
import { TriggerMenu } from '@ui-sdk/react/trigger-menu';
import { use, useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { Suspense } from '@/components/suspense';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { useLiveFields } from '@/components/presence-avatars';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';
import { CustomBlock, type BlockEdit } from './custom-block';
import { AttachedImage, Grid, GridColumn, Lead, Small, StickyBarsMargin, TextColorMark } from './extensions';
import { editorTriggers, MentionNode, mergeTagNode, tiptapAdapter, triggerMenuKeys } from './mentions';
import { FloatingToolbars, RichEditorToolbar, toolsOf } from './toolbar';
import { ToolsProvider } from './tools-context';
import { documentKey, useCollaboration, type CollaborationTarget } from './use-collaboration';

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

// By token. They outlive the editor, as a tab that hides it unmounts it.
const previews = new Map<string, string>();

// By the field's extensions, which every editor with the same ones shares.
const extensionLoads = new Map<string, Promise<AnyExtension[]>>();

// An extension that registered none, or whose module fails to load, is reported and left out, so that the editor works
// without it.
function loadExtensions(names: string[]): Promise<AnyExtension[]> {
    const key = names.join('\n');
    let load = extensionLoads.get(key);
    if (!load) {
        load = Promise.all(
            names.map((name) => {
                const loader = registeredEditorExtensions(name);
                if (!loader) {
                    console.error(`halogen: the rich editor extension ${name} registered no TipTap extensions`);
                    return [];
                }
                return loader().then(
                    (module) => module.default as AnyExtension[],
                    (error: unknown) => {
                        console.error(`halogen: the rich editor extension ${name} failed to load:`, error);
                        return [];
                    },
                );
            }),
        ).then((lists) => lists.flat());
        extensionLoads.set(key, load);
    }
    return load;
}

const NO_EXTENSIONS: AnyExtension[] = [];

// The server sanitizes whatever it receives. An attached image uploads to `{panel}/uploads`, then goes in with its
// token in `data-id`. A `collaborative` editor of a record's live form edits one document with the others there, which
// saving publishes; a save settles the images attached in it, whose paths and URLs then reach every open editor. A
// read-only or disabled editor joins no document, as the server lets no one join one that they can't write.
export function RichEditorField(props: Props) {
    const { extensions } = props.component;
    const registered = extensions?.length ? use(loadExtensions(extensions)) : NO_EXTENSIONS;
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
    const [source] = useState(() => (id: string) => sources.current?.[id] ?? previews.get(id));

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
    } satisfies Settings);
    const ownExtensions = useMemo(
        () => editorExtensions(JSON.parse(settings) as Settings, registered, isMenuOpen, setBlockEdit, source),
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
                    role: 'textbox',
                    'aria-multiline': 'true',
                    'aria-label': label,
                    'aria-invalid': String(!!error),
                    ...(disabled ? { 'aria-disabled': 'true' } : readOnly ? { 'aria-readonly': 'true' } : {}),
                    ...(ariaDescribedBy ? { 'aria-describedby': ariaDescribedBy } : {}),
                    class: cn(
                        'rich-content px-3 py-2 outline-none max-md:text-base/relaxed',
                        'editor-content',
                        'editor-placeholder',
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
                // The image shows from this page's preview, which no other browser of a shared document could open.
                previews.set(token, URL.createObjectURL(file));
                const image = { type: 'image', attrs: { alt: file.name, id: token } };
                editor.chain().focus().insertContentAt(editor.state.selection.to, image).run();
                leaveImage(editor);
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
        () => (editor && triggers.length > 0 ? tiptapAdapter(editor) : undefined),
        [editor, triggers],
    );

    const floating = component.floatingToolbars ?? {};
    const tools = [...new Set([...toolsOf(toolbarButtons), ...Object.values(floating).flat()])];

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div ref={box} className="relative">
                <div
                    className={cn(
                        'rounded-lg border border-input bg-transparent shadow-xs transition-(--control-transition) focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 overflow-clip',
                        error &&
                            'border-destructive ring-3 ring-destructive/20 dark:border-destructive/50 dark:ring-destructive/40',
                        controlState({ readOnly, disabled }),
                    )}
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
                </div>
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
                            const attrs = { id: blockEdit.block.id, config };
                            const { pos } = blockEdit;
                            if (pos === undefined) {
                                // After the selection, so that a block that the user selected stays.
                                const at = editor.state.selection.to;
                                editor.chain().focus().insertContentAt(at, { type: 'customBlock', attrs }).run();
                            } else {
                                editor
                                    .chain()
                                    .focus()
                                    .command(({ tr }) => {
                                        tr.setNodeMarkup(pos, undefined, attrs);
                                        return true;
                                    })
                                    .run();
                            }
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

// An inserted image stays selected, and what the user types or inserts next would replace it.
function leaveImage(editor: Editor) {
    const { doc, selection } = editor.state;
    if (doc.resolve(selection.to).nodeAfter?.isTextblock) editor.commands.setTextSelection(selection.to + 1);
}

type Settings = {
    placeholder: string;
    linkProtocols: string[];
    colors: TextColor[];
    resizableImages: boolean;
    expand: string;
    collapse: string;
    // `''` outside a resource's form, where the editor takes no mention or block.
    url: string;
    blocks: RichEditorBlock[];
    mentions: boolean;
    mergeTags: MergeTag[];
    // A shared document's own history replaces the editor's undo.
    collaborative: boolean;
};

// The nodes and marks that the server's allow-list keeps, with the custom blocks, mentions and merge tags that the
// field declares.
function editorExtensions(
    settings: Settings,
    registered: AnyExtension[],
    isMenuOpen: () => boolean,
    edit: (edit: BlockEdit) => void,
    source: (id: string) => string | undefined,
): AnyExtension[] {
    const declared: AnyExtension[] = [];
    if (settings.url && settings.blocks.length > 0) {
        declared.push(CustomBlock.configure({ url: settings.url, blocks: settings.blocks, edit }));
    }
    const mentions = !!settings.url && settings.mentions;
    if (mentions) declared.push(MentionNode);
    if (settings.mergeTags.length > 0) declared.push(mergeTagNode(settings.mergeTags));
    if (mentions || settings.mergeTags.length > 0) declared.push(triggerMenuKeys(isMenuOpen));
    return [
        StarterKit.configure({
            heading: { levels: [1, 2, 3, 4, 5, 6] },
            link: { openOnClick: false, protocols: ['mailto', 'tel', ...settings.linkProtocols] },
            ...(settings.collaborative ? { undoRedo: false as const } : {}),
        }),
        Subscript,
        Superscript,
        Highlight,
        Small,
        TextColorMark.configure({ colors: settings.colors }),
        TextAlign.configure({ types: ['heading', 'paragraph'], alignments: ['start', 'center', 'end', 'justify'] }),
        Lead,
        Details.configure({
            renderToggleButton: ({ element, isOpen }) => {
                element.setAttribute('aria-label', isOpen ? settings.collapse : settings.expand);
                element.setAttribute('aria-expanded', String(isOpen));
            },
        }),
        DetailsSummary,
        DetailsContent,
        TableKit,
        Grid,
        GridColumn,
        AttachedImage.configure({
            source,
            ...(settings.resizableImages && { resize: { enabled: true, alwaysPreserveAspectRatio: true } }),
        }),
        Placeholder.configure({ placeholder: settings.placeholder }),
        StickyBarsMargin,
        ...declared,
        ...registered,
    ];
}

// An attached image shows from the URL that `urls` gives its path, or from this page's preview of an upload.
export function toContent(value: FormDataConvertible, urls?: Record<string, string>): string | JSONContent {
    const source = (id: string) => urls?.[id] ?? previews.get(id);
    if (typeof value === 'string') {
        if (!value.includes('data-id')) return value;
        const document = new DOMParser().parseFromString(value, 'text/html');
        for (const image of document.querySelectorAll('img[data-id]')) {
            const src = source(image.getAttribute('data-id') ?? '');
            if (src) image.setAttribute('src', src);
        }
        return document.body.innerHTML;
    }
    if (isDocument(value)) return withSources(value, source);
    return '';
}

function withSources(node: JSONContent, source: (id: string) => string | undefined): JSONContent {
    const src = node.type === 'image' && typeof node.attrs?.id === 'string' ? source(node.attrs.id) : undefined;
    return {
        ...node,
        ...(src ? { attrs: { ...node.attrs, src } } : {}),
        ...(node.content ? { content: node.content.map((child) => withSources(child, source)) } : {}),
    };
}

// An editor is empty while it holds one empty paragraph or heading, and an empty table or section is content.
function toValue(editor: Editor, json: boolean, nullable: boolean): FormDataConvertible {
    const { doc } = editor.state;
    if (editor.isEmpty && doc.childCount === 1 && doc.firstChild?.isTextblock) return json || nullable ? null : '';
    return json ? (editor.getJSON() as FormDataConvertible) : editor.getHTML();
}

// Compared as documents, since the editor writes a value's HTML its own way, such as a link's attributes in its order.
function holds({ schema, state }: Editor, value: FormDataConvertible): boolean {
    return withoutLastLine(state.doc).eq(withoutLastLine(createDocument(toContent(value), schema)));
}

// TipTap ends a document whose last block is a list or an image with an empty paragraph.
function withoutLastLine(doc: ProseMirrorNode): ProseMirrorNode {
    const last = doc.lastChild;
    return last?.type.name === 'paragraph' && last.childCount === 0
        ? doc.cut(0, doc.content.size - last.nodeSize)
        : doc;
}

function isDocument(value: unknown): value is JSONContent {
    return isObject(value) && 'type' in value;
}
