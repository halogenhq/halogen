import {
    cspNonce,
    errorId,
    proseClass,
    type FieldProps,
    type MergeTag,
    type RichEditor,
    type RichEditorBlock,
    type TextColor,
} from '@halogenhq/core';
import { registeredEditorExtensions } from '@halogenhq/core/registry';
import { editorUrl } from '@halogenhq/core/rich-content';
import { uploadError, uploadFile, type UploadTarget } from '@halogenhq/core/upload';
import type { FormDataConvertible } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import type { AnyExtension } from '@tiptap/core';
import { Details, DetailsContent, DetailsSummary } from '@tiptap/extension-details';
import Highlight from '@tiptap/extension-highlight';
import Subscript from '@tiptap/extension-subscript';
import Superscript from '@tiptap/extension-superscript';
import { TableKit } from '@tiptap/extension-table';
import TextAlign from '@tiptap/extension-text-align';
import { Placeholder } from '@tiptap/extensions';
import { EditorContent, useEditor, type Editor, type JSONContent } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { createFileInputController, FileInput } from '@ui-sdk/react/file-input';
import { TriggerMenu } from '@ui-sdk/react/trigger-menu';
import { cn } from 'cn';
import { lazy, use, useEffect, useMemo, useRef, useState } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { Suspense } from '@/components/suspense';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { useLiveFields } from '@/components/presence-avatars';
import { Field, FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { CustomBlock, type BlockEdit } from './custom-block';
import { AttachedImage, Grid, GridColumn, Lead, Small, TextColorMark } from './extensions';
import {
    editorTriggers,
    MentionNode,
    mergeTagNode,
    tiptapAdapter,
    triggerMenuKeys,
    type TriggerMenuState,
} from './mentions';
import { FloatingToolbars, RichEditorToolbar, toolsOf } from './toolbar';
import { ToolsProvider } from './tools-context';
import { documentKey, useCollaboration, type CollaborationTarget } from './use-collaboration';

/** A custom block's modal, which loads the form renderer, so it loads as it first opens. */
const BlockDialog = lazy(() => import('./block-dialog').then((module) => ({ default: module.BlockDialog })));

type Props = FieldProps<RichEditor> & {
    /** What an attachment uploads for, which its token binds to. Without it, the editor attaches no file. */
    target?: UploadTarget;
    /** The field's path, which the upload names: its name, or in a repeater's items, as `speakers.bio`. */
    path?: string;
    /** The URLs of the images that the record holds, by path. */
    urls?: Record<string, string>;
    /** Counts an upload as pending in the form store, until the returned function ends it. */
    trackUpload?: () => () => void;
    /** The URL of the resource whose form holds the editor, under which it searches mentions and previews blocks. */
    resourceUrl?: string;
};

/** The attachments' File Input holds no file: each goes to the upload as it is chosen. */
const NO_FILES: File[] = [];

/** The previews of the images this page attached, by token, which outlive the editor, as a tab that hides it unmounts it. */
const previews = new Map<string, string>();

/** The loads of the plugins' extensions, by the field's plugins, which every editor with the same plugins shares. */
const pluginLoads = new Map<string, Promise<AnyExtension[]>>();

/**
 * The TipTap extensions of the plugins named `plugins`, which their asset modules register. A plugin that registered
 * none, or whose module fails to load, is reported and left out, so that the editor works without it.
 */
function pluginExtensions(plugins: string[]): Promise<AnyExtension[]> {
    const key = plugins.join('\n');
    let load = pluginLoads.get(key);
    if (!load) {
        load = Promise.all(
            plugins.map((name) => {
                const loader = registeredEditorExtensions(name);
                if (!loader) {
                    console.error(`halogen: the rich editor plugin ${name} registered no extensions`);
                    return [];
                }
                return loader().then(
                    (module) => module.default as AnyExtension[],
                    (error: unknown) => {
                        console.error(
                            `halogen: the extensions of the rich editor plugin ${name} failed to load:`,
                            error,
                        );
                        return [];
                    },
                );
            }),
        ).then((lists) => lists.flat());
        pluginLoads.set(key, load);
    }
    return load;
}

const NO_PLUGINS: AnyExtension[] = [];

/**
 * A rich text editor on TipTap, whose value is HTML, or with `json`, TipTap's JSON document, or `null` when it is empty
 * and the column takes it. The server sanitizes whatever it receives. The toolbar holds `toolbarButtons` in their
 * groups and dropdowns, as one tab stop whose items the arrow keys move between, and stays in view as the page scrolls
 * unless `withoutStickyToolbar`. A floating toolbar shows beside the cursor in its node. The attach tool opens UI SDK's
 * File Input's picker, which refuses a file of another type; each image it takes uploads to `{panel}/uploads` as a file
 * upload's file, then goes in with its token in `data-id`; the form doesn't save
 * while it uploads. An image the record holds shows from its URL in `urls`, and an upload from this page's preview. The
 * editor suspends until the extensions of its `plugins` load. A `collaborative` editor of a record's live form edits
 * one document with the others there: it syncs with the record's draft of the field, shows their carets, and writes
 * what the document holds into the form, which saving publishes; a save settles the images attached in it, whose paths
 * and URLs then reach every open editor. A read-only or disabled editor joins no document, as the server lets no one
 * join one that they can't write: it has no toolbar, looks as the other controls do then, and says so to screen
 * readers. There, and where the server refuses to let the user join the document, it is an editor like any other.
 */
export function RichEditorField(props: Props) {
    const { plugins } = props.component;
    const extensions = plugins?.length ? use(pluginExtensions(plugins)) : NO_PLUGINS;
    return <EditorField {...props} plugins={extensions} />;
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
    plugins,
}: Props & { plugins: AnyExtension[] }) {
    const { name, label, placeholder, readOnly, nullable, json, toolbarButtons } = component;
    const { panel, auth } = usePage().props;
    const t = useTranslator();
    const live = useLiveFields();
    const locked = disabled || !!readOnly;
    // The value the editor wrote last, which a value from elsewhere, such as a reset, differs from.
    const written = useRef(value);
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();
    const [picker] = useState(createFileInputController);
    const box = useRef<HTMLDivElement>(null);
    const [blockEdit, setBlockEdit] = useState<BlockEdit | null>(null);
    // Whether the Trigger Menu is open, which its keys' extension reads for the editor's life.
    const [menu] = useState<TriggerMenuState>(() => ({ open: false }));

    // The URLs that show the attached images, by path or token: the record's, and this page's previews of uploads.
    const sources = useRef(urls);
    sources.current = urls;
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
        () => editorExtensions(JSON.parse(settings) as Settings, plugins, menu, setBlockEdit, source),
        [settings, plugins, menu, source],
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
                        proseClass,
                        'px-3 py-2 outline-none max-md:text-base',
                        editingClass,
                        '[&_p.is-editor-empty:first-child]:before:pointer-events-none [&_p.is-editor-empty:first-child]:before:float-start [&_p.is-editor-empty:first-child]:before:h-0 [&_p.is-editor-empty:first-child]:before:text-muted-foreground [&_p.is-editor-empty:first-child]:before:content-[attr(data-placeholder)]',
                    ),
                    style: `min-height: ${component.minHeight ?? '10rem'};${component.maxHeight ? ` max-height: ${component.maxHeight}; overflow-y: auto;` : ''}`,
                },
            },
            onUpdate: ({ editor }) => {
                if (loading) return;
                const next = toValue(editor, !!json, !!nullable);
                if (collaborating && isSame(next, written.current)) return;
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
        if (!editor || collaborating || isSame(value, written.current)) return;
        written.current = value;
        editor.commands.setContent(toContent(value, urls), { emitUpdate: false });
    }, [editor, collaborating, value, urls]);

    // Once the document holds the draft, the form takes what it holds, which others may have edited since the save. A
    // document that started from the saved value leaves the form as it was.
    const seeded = !!collaborating?.seeded;
    const synced = !!collaborating && !waiting;
    useEffect(() => {
        if (!editor || !synced) return;
        const next = toValue(editor, !!json, !!nullable);
        written.current = next;
        if (!seeded && !isSame(next, value)) onChange(next);
        // Once per load of the document.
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
                setFailure(t('forms.fields.file_upload.too_large', { size: maxSize }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                const token = await uploadFile({ panelPath: panel.path, target, field: path ?? name, file });
                // The image shows from this page's preview, which no other browser of a shared document could open.
                previews.set(token, URL.createObjectURL(file));
                editor
                    .chain()
                    .focus()
                    .insertContent({ type: 'image', attrs: { alt: file.name, id: token } })
                    .run();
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
                        'rounded-lg border border-input bg-transparent shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 overflow-clip dark:bg-input/30',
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
                            menu.open = open;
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

/**
 * The styles of what the editor draws beyond its content: a collapsible section's toggle beside its summary and
 * content, its content hidden while it is closed, the dashed bounds of a grid's columns, and the others' carets with
 * their names.
 */
const editingClass = [
    '[&_[data-type=details]]:my-2 [&_[data-type=details]]:flex [&_[data-type=details]]:gap-1 [&_[data-type=details]]:rounded-md [&_[data-type=details]]:border [&_[data-type=details]]:p-2',
    "[&_[data-type=details]>button]:size-6 [&_[data-type=details]>button]:shrink-0 [&_[data-type=details]>button]:rounded [&_[data-type=details]>button]:text-muted-foreground [&_[data-type=details]>button]:before:content-['▸'] [&_[data-type=details].is-open>button]:rotate-90",
    '[&_[data-type=details]>div]:min-w-0 [&_[data-type=details]>div]:flex-1 [&_[data-type=details]_summary]:font-medium [&_[data-type=detailsContent][hidden]]:hidden',
    '[&_[data-type=gridColumn]]:min-w-0 [&_[data-type=gridColumn]]:rounded [&_[data-type=gridColumn]]:border [&_[data-type=gridColumn]]:border-dashed [&_[data-type=gridColumn]]:p-2',
    '[&_.collaboration-caret]:pointer-events-none [&_.collaboration-caret]:relative [&_.collaboration-caret]:-mx-px [&_.collaboration-caret]:border-x [&_.collaboration-caret]:break-normal',
    '[&_.collaboration-caret-label]:absolute [&_.collaboration-caret-label]:-top-5 [&_.collaboration-caret-label]:-start-px [&_.collaboration-caret-label]:rounded-sm [&_.collaboration-caret-label]:rounded-es-none [&_.collaboration-caret-label]:px-1 [&_.collaboration-caret-label]:text-xs [&_.collaboration-caret-label]:font-medium [&_.collaboration-caret-label]:whitespace-nowrap [&_.collaboration-caret-label]:text-white',
].join(' ');

/** What the editor's extensions take of the field's schema and of the page's messages. */
type Settings = {
    placeholder: string;
    linkProtocols: string[];
    colors: TextColor[];
    resizableImages: boolean;
    expand: string;
    collapse: string;
    /** The editor's own routes, or `''` outside a resource's form, where it takes no mention or block. */
    url: string;
    blocks: RichEditorBlock[];
    mentions: boolean;
    mergeTags: MergeTag[];
    /** Whether the editor binds a shared document, whose own history replaces the editor's undo. */
    collaborative: boolean;
};

/**
 * The editor's extensions: the nodes and marks that the server's allow-list keeps, with the field's options, and the
 * custom blocks, mentions and merge tags that it declares.
 */
function editorExtensions(
    settings: Settings,
    plugins: AnyExtension[],
    menu: TriggerMenuState,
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
    if (mentions || settings.mergeTags.length > 0) declared.push(triggerMenuKeys(menu));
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
        ...declared,
        ...plugins,
    ];
}

/**
 * The content the editor starts from for the field's value: HTML or a JSON document, whose attached images show from
 * the URL that `urls` gives their path, or from this page's preview of an upload.
 */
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

/**
 * The value the editor writes: its HTML or JSON document, or for an empty editor, `null` or an empty string. An editor
 * is empty while it holds one empty paragraph or heading, and an empty table or section is content.
 */
function toValue(editor: Editor, json: boolean, nullable: boolean): FormDataConvertible {
    const { doc } = editor.state;
    if (editor.isEmpty && doc.childCount === 1 && doc.firstChild?.isTextblock) return json || nullable ? null : '';
    return json ? (editor.getJSON() as FormDataConvertible) : editor.getHTML();
}

function isDocument(value: unknown): value is JSONContent {
    return typeof value === 'object' && value !== null && !Array.isArray(value) && 'type' in value;
}

function isSame(a: FormDataConvertible, b: FormDataConvertible) {
    return a === b || (typeof a === 'object' && typeof b === 'object' && JSON.stringify(a) === JSON.stringify(b));
}
