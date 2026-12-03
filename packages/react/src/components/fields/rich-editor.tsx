import type { FormDataConvertible } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import Image from '@tiptap/extension-image';
import Subscript from '@tiptap/extension-subscript';
import Superscript from '@tiptap/extension-superscript';
import TextAlign from '@tiptap/extension-text-align';
import { Placeholder } from '@tiptap/extensions';
import { EditorContent, useEditor, useEditorState, type Editor, type JSONContent } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { cn } from 'cn';
import {
    BoldIcon,
    CodeIcon,
    CodeXmlIcon,
    Heading1Icon,
    Heading2Icon,
    Heading3Icon,
    ImagePlusIcon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    MinusIcon,
    PilcrowIcon,
    Redo2Icon,
    RemoveFormattingIcon,
    StrikethroughIcon,
    SubscriptIcon,
    SuperscriptIcon,
    TextAlignCenterIcon,
    TextAlignEndIcon,
    TextAlignJustifyIcon,
    TextAlignStartIcon,
    TextQuoteIcon,
    UnderlineIcon,
    Undo2Icon,
    type LucideIcon,
} from 'lucide-react';
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { toggleVariants } from '@/components/ui/toggle';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator, type MessageKey } from '@/lib/i18n';
import { proseClass } from '@/lib/prose';
import { uploadError, uploadFile } from '@/lib/upload';
import type { FieldProps, RichEditor, RichEditorTool } from '@/types';

type Props = FieldProps<RichEditor> & {
    /** The slug of the resource whose form holds the field, which an attachment's upload names. */
    resource?: string;
    /** The URLs of the images that the record holds, by path. */
    urls?: Record<string, string>;
    /** Counts an upload as pending in the form store, until the returned function ends it. */
    trackUpload?: () => () => void;
};

/** A button of the toolbar: what it shows, what it does, and whether it is on where the cursor is. */
type Tool = {
    icon: LucideIcon;
    label: MessageKey;
    run?: (editor: Editor) => void;
    isActive?: (editor: Editor) => boolean;
};

const tools: Record<Exclude<RichEditorTool, 'link' | 'attachFiles'>, Tool> = {
    bold: {
        icon: BoldIcon,
        label: 'forms.fields.editor.bold',
        run: (editor) => editor.chain().focus().toggleBold().run(),
        isActive: (editor) => editor.isActive('bold'),
    },
    italic: {
        icon: ItalicIcon,
        label: 'forms.fields.editor.italic',
        run: (editor) => editor.chain().focus().toggleItalic().run(),
        isActive: (editor) => editor.isActive('italic'),
    },
    underline: {
        icon: UnderlineIcon,
        label: 'forms.fields.editor.underline',
        run: (editor) => editor.chain().focus().toggleUnderline().run(),
        isActive: (editor) => editor.isActive('underline'),
    },
    strike: {
        icon: StrikethroughIcon,
        label: 'forms.fields.editor.strike',
        run: (editor) => editor.chain().focus().toggleStrike().run(),
        isActive: (editor) => editor.isActive('strike'),
    },
    subscript: {
        icon: SubscriptIcon,
        label: 'forms.fields.editor.subscript',
        run: (editor) => editor.chain().focus().toggleSubscript().run(),
        isActive: (editor) => editor.isActive('subscript'),
    },
    superscript: {
        icon: SuperscriptIcon,
        label: 'forms.fields.editor.superscript',
        run: (editor) => editor.chain().focus().toggleSuperscript().run(),
        isActive: (editor) => editor.isActive('superscript'),
    },
    code: {
        icon: CodeIcon,
        label: 'forms.fields.editor.code',
        run: (editor) => editor.chain().focus().toggleCode().run(),
        isActive: (editor) => editor.isActive('code'),
    },
    paragraph: {
        icon: PilcrowIcon,
        label: 'forms.fields.editor.paragraph',
        run: (editor) => editor.chain().focus().setParagraph().run(),
        isActive: (editor) => editor.isActive('paragraph'),
    },
    h1: {
        icon: Heading1Icon,
        label: 'forms.fields.editor.h1',
        run: (editor) => editor.chain().focus().toggleHeading({ level: 1 }).run(),
        isActive: (editor) => editor.isActive('heading', { level: 1 }),
    },
    h2: {
        icon: Heading2Icon,
        label: 'forms.fields.editor.h2',
        run: (editor) => editor.chain().focus().toggleHeading({ level: 2 }).run(),
        isActive: (editor) => editor.isActive('heading', { level: 2 }),
    },
    h3: {
        icon: Heading3Icon,
        label: 'forms.fields.editor.h3',
        run: (editor) => editor.chain().focus().toggleHeading({ level: 3 }).run(),
        isActive: (editor) => editor.isActive('heading', { level: 3 }),
    },
    alignStart: {
        icon: TextAlignStartIcon,
        label: 'forms.fields.editor.align_start',
        run: (editor) => editor.chain().focus().setTextAlign('start').run(),
        isActive: (editor) => editor.isActive({ textAlign: 'start' }),
    },
    alignCenter: {
        icon: TextAlignCenterIcon,
        label: 'forms.fields.editor.align_center',
        run: (editor) => editor.chain().focus().setTextAlign('center').run(),
        isActive: (editor) => editor.isActive({ textAlign: 'center' }),
    },
    alignEnd: {
        icon: TextAlignEndIcon,
        label: 'forms.fields.editor.align_end',
        run: (editor) => editor.chain().focus().setTextAlign('end').run(),
        isActive: (editor) => editor.isActive({ textAlign: 'end' }),
    },
    alignJustify: {
        icon: TextAlignJustifyIcon,
        label: 'forms.fields.editor.align_justify',
        run: (editor) => editor.chain().focus().setTextAlign('justify').run(),
        isActive: (editor) => editor.isActive({ textAlign: 'justify' }),
    },
    blockquote: {
        icon: TextQuoteIcon,
        label: 'forms.fields.editor.blockquote',
        run: (editor) => editor.chain().focus().toggleBlockquote().run(),
        isActive: (editor) => editor.isActive('blockquote'),
    },
    codeBlock: {
        icon: CodeXmlIcon,
        label: 'forms.fields.editor.code_block',
        run: (editor) => editor.chain().focus().toggleCodeBlock().run(),
        isActive: (editor) => editor.isActive('codeBlock'),
    },
    bulletList: {
        icon: ListIcon,
        label: 'forms.fields.editor.bullet_list',
        run: (editor) => editor.chain().focus().toggleBulletList().run(),
        isActive: (editor) => editor.isActive('bulletList'),
    },
    orderedList: {
        icon: ListOrderedIcon,
        label: 'forms.fields.editor.ordered_list',
        run: (editor) => editor.chain().focus().toggleOrderedList().run(),
        isActive: (editor) => editor.isActive('orderedList'),
    },
    horizontalRule: {
        icon: MinusIcon,
        label: 'forms.fields.editor.horizontal_rule',
        run: (editor) => editor.chain().focus().setHorizontalRule().run(),
    },
    clearFormatting: {
        icon: RemoveFormattingIcon,
        label: 'forms.fields.editor.clear_formatting',
        run: (editor) => editor.chain().focus().unsetAllMarks().clearNodes().run(),
    },
    undo: {
        icon: Undo2Icon,
        label: 'forms.fields.editor.undo',
        run: (editor) => editor.chain().focus().undo().run(),
    },
    redo: {
        icon: Redo2Icon,
        label: 'forms.fields.editor.redo',
        run: (editor) => editor.chain().focus().redo().run(),
    },
};

/**
 * An image that holds the file it shows in `data-id`: a stored file's path, or until the save stores it, an upload's
 * token. A private file's image has no `src` in the stored content, so the editor shows it from its signed URL.
 */
const AttachedImage = Image.extend({
    addAttributes() {
        return {
            ...this.parent?.(),
            id: {
                default: null,
                parseHTML: (element) => element.getAttribute('data-id'),
                renderHTML: (attributes) => (attributes.id ? { 'data-id': attributes.id } : {}),
            },
        };
    },
    parseHTML() {
        return [{ tag: 'img[src]:not([src^="data:"])' }, { tag: 'img[data-id]' }];
    },
});

/** The previews of the images this page attached, by token, which outlive the editor, as a tab that hides it unmounts it. */
const previews = new Map<string, string>();

/**
 * A rich text editor on TipTap, whose value is HTML, or with `json`, TipTap's JSON document, or `null` when it is empty
 * and the column takes it. The server sanitizes whatever it receives. The toolbar holds `toolbarButtons` in their
 * groups, as one tab stop whose buttons the arrow keys move between. Attaching an image uploads it to
 * `{panel}/uploads` as a file upload's file, then inserts it with its token in `data-id`; the form doesn't save while
 * it uploads. An image the record holds shows from its URL in `urls`.
 */
export function RichEditorField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled, resource, urls, trackUpload } =
        props;
    const { name, label, helperText, placeholder, readOnly, nullable, json, toolbarButtons } = component;
    const { panel } = usePage().props;
    const t = useTranslator();
    const locked = disabled || !!readOnly;
    // The value the editor wrote last, which a value from elsewhere, such as a reset, differs from.
    const written = useRef(value);
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();
    const picker = useRef<HTMLInputElement>(null);

    // Kept across renders: the editor compares its options on each render, and new extensions would differ.
    const extensions = useMemo(
        () => [
            StarterKit.configure({
                heading: { levels: [1, 2, 3] },
                link: { openOnClick: false, protocols: ['mailto', 'tel'] },
            }),
            Subscript,
            Superscript,
            TextAlign.configure({ types: ['heading', 'paragraph'], alignments: ['start', 'center', 'end', 'justify'] }),
            AttachedImage,
            Placeholder.configure({ placeholder: placeholder ?? '' }),
        ],
        [placeholder],
    );
    const editor = useEditor({
        extensions,
        content: toContent(value, urls),
        editable: !locked,
        editorProps: {
            attributes: {
                id,
                role: 'textbox',
                'aria-multiline': 'true',
                'aria-label': label,
                'aria-invalid': String(!!error),
                ...(ariaDescribedBy ? { 'aria-describedby': ariaDescribedBy } : {}),
                class: cn(
                    proseClass,
                    'min-h-40 px-3 py-2 outline-none',
                    '[&_p.is-editor-empty:first-child]:before:pointer-events-none [&_p.is-editor-empty:first-child]:before:float-left [&_p.is-editor-empty:first-child]:before:h-0 [&_p.is-editor-empty:first-child]:before:text-muted-foreground [&_p.is-editor-empty:first-child]:before:content-[attr(data-placeholder)]',
                ),
            },
        },
        onUpdate: ({ editor }) => {
            const next = toValue(editor, !!json, !!nullable);
            written.current = next;
            onChange(next);
        },
        onBlur: () => onBlur?.(),
    });

    useEffect(() => {
        if (!editor || isSame(value, written.current)) return;
        written.current = value;
        editor.commands.setContent(toContent(value, urls), { emitUpdate: false });
    }, [editor, value, urls]);

    useEffect(() => editor?.setEditable(!locked), [editor, locked]);

    const attach = async (files: FileList | null) => {
        if (!editor) return;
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
                const token = await uploadFile({ panelPath: panel.path, resource, field: name, file });
                const preview = URL.createObjectURL(file);
                previews.set(token, preview);
                editor
                    .chain()
                    .focus()
                    .insertContent({ type: 'image', attrs: { src: preview, alt: file.name, id: token } })
                    .run();
            } catch (failure) {
                setFailure(uploadError(failure) ?? t('forms.fields.file_upload.failed'));
            } finally {
                setUploading((count) => count - 1);
                end?.();
            }
        }
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div
                className={cn(
                    'overflow-hidden rounded-lg border border-input bg-transparent shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50 dark:bg-input/30',
                    error && 'border-destructive ring-destructive/20 dark:ring-destructive/40',
                    locked && 'opacity-50',
                )}
            >
                {editor && !locked && (
                    <Toolbar
                        editor={editor}
                        groups={toolbarButtons}
                        label={t('forms.fields.editor.toolbar', { label })}
                        onAttach={() => picker.current?.click()}
                    />
                )}
                <EditorContent editor={editor} />
            </div>
            <input
                ref={picker}
                type="file"
                hidden
                tabIndex={-1}
                multiple
                accept={component.fileAttachmentsAcceptedFileTypes.join(',') || 'image/*'}
                onChange={(event) => {
                    void attach(event.target.files);
                    event.target.value = '';
                }}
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
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/**
 * The toolbar: one tab stop, the button last focused, whose neighbours the arrow keys, Home and End reach. A button is
 * pressed while its format is on where the cursor is.
 */
function Toolbar({
    editor,
    groups,
    label,
    onAttach,
}: {
    editor: Editor;
    groups: RichEditorTool[][];
    label: string;
    onAttach: () => void;
}) {
    const t = useTranslator();
    const [current, setCurrent] = useState(0);
    const state = useEditorState({
        editor,
        selector: ({ editor }) => ({
            active: Object.fromEntries(
                Object.entries(tools).map(([tool, { isActive }]) => [tool, isActive?.(editor) ?? false]),
            ),
            link: editor.isActive('link'),
            canUndo: editor.can().undo(),
            canRedo: editor.can().redo(),
        }),
    });
    const stop = Math.min(current, groups.flat().length - 1);

    const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
        const buttons = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('button[data-tool]'));
        const from = buttons.indexOf(document.activeElement as HTMLButtonElement);
        const forward = getComputedStyle(event.currentTarget).direction === 'rtl' ? -1 : 1;
        const to = {
            ArrowRight: from + forward,
            ArrowLeft: from - forward,
            Home: 0,
            End: buttons.length - 1,
        }[event.key];
        if (to === undefined || from === -1) return;
        event.preventDefault();
        buttons[(to + buttons.length) % buttons.length]?.focus();
    };

    let index = -1;
    return (
        <div
            role="toolbar"
            aria-label={label}
            onKeyDown={onKeyDown}
            className="flex flex-wrap items-center gap-1 border-b border-input p-1"
        >
            {groups.map((group, groupIndex) => (
                <div key={groupIndex} className="flex items-center gap-0.5 not-first:border-s not-first:ps-1">
                    {group.map((tool) => {
                        index += 1;
                        const position = index;
                        const shared = {
                            'data-tool': tool,
                            tabIndex: position === stop ? 0 : -1,
                            onFocus: () => setCurrent(position),
                            className: toggleVariants({ size: 'sm' }),
                        };
                        if (tool === 'link') {
                            return <LinkTool key={tool} editor={editor} active={!!state?.link} button={shared} />;
                        }
                        if (tool === 'attachFiles') {
                            return (
                                <ToolButton
                                    key={tool}
                                    {...shared}
                                    label={t('forms.fields.editor.attach_files')}
                                    onClick={onAttach}
                                >
                                    <ImagePlusIcon aria-hidden="true" />
                                </ToolButton>
                            );
                        }
                        const { icon: ToolIcon, label: toolLabel, run, isActive } = tools[tool];
                        const unavailable =
                            (tool === 'undo' && !state?.canUndo) || (tool === 'redo' && !state?.canRedo);
                        return (
                            <ToolButton
                                key={tool}
                                {...shared}
                                label={t(toolLabel)}
                                pressed={isActive ? !!state?.active[tool] : undefined}
                                unavailable={unavailable}
                                onClick={() => run?.(editor)}
                            >
                                <ToolIcon aria-hidden="true" />
                            </ToolButton>
                        );
                    })}
                </div>
            ))}
        </div>
    );
}

type ButtonProps = {
    'data-tool': string;
    tabIndex: number;
    onFocus: () => void;
    className: string;
};

/** A button of the toolbar. One that is unavailable, such as undo with nothing to undo, stays focusable. */
function ToolButton({
    label,
    pressed,
    unavailable,
    onClick,
    children,
    ...button
}: ButtonProps & {
    label: string;
    pressed?: boolean;
    unavailable?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            {...button}
            className={cn(button.className, 'aria-disabled:opacity-50')}
            aria-label={label}
            title={label}
            aria-pressed={pressed}
            aria-disabled={unavailable || undefined}
            // Keeps the editor's selection, which a click on the button would otherwise move focus away from.
            onMouseDown={(event) => event.preventDefault()}
            onClick={unavailable ? undefined : onClick}
        >
            {children}
        </button>
    );
}

/** The link button, which opens a popover that sets the selection's link, or removes it. */
function LinkTool({ editor, active, button }: { editor: Editor; active: boolean; button: ButtonProps }) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const [href, setHref] = useState('');
    const label = t('forms.fields.editor.link');

    const apply = (next: string) => {
        const chain = editor.chain().focus().extendMarkRange('link');
        (next.trim() === '' ? chain.unsetLink() : chain.setLink({ href: next.trim() })).run();
        setOpen(false);
    };

    return (
        <Popover
            open={open}
            onOpenChange={(next) => {
                if (next) setHref((editor.getAttributes('link').href as string | undefined) ?? '');
                setOpen(next);
            }}
        >
            <PopoverTrigger
                render={
                    <button type="button" {...button} aria-label={label} title={label} aria-pressed={active}>
                        <LinkIcon aria-hidden="true" />
                    </button>
                }
            />
            <PopoverContent align="start">
                <form
                    className="flex flex-col gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        apply(href);
                    }}
                >
                    <Input
                        type="url"
                        inputMode="url"
                        aria-label={t('forms.fields.editor.link_url')}
                        value={href}
                        onChange={(event) => setHref(event.target.value)}
                    />
                    <div className="flex justify-end gap-2">
                        {active && (
                            <Button type="button" variant="ghost" size="sm" onClick={() => apply('')}>
                                {t('forms.fields.editor.unlink')}
                            </Button>
                        )}
                        <Button type="submit" size="sm">
                            {t('forms.fields.editor.apply')}
                        </Button>
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    );
}

/**
 * The content the editor starts from for the field's value: HTML or a JSON document, whose attached images show from
 * the URL that `urls` gives their path, or from this page's preview of an upload.
 */
export function toContent(value: FormDataConvertible, urls: Record<string, string> | undefined): string | JSONContent {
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

/** The value the editor writes: its HTML or JSON document, or for an empty editor, `null` or an empty string. */
function toValue(editor: Editor, json: boolean, nullable: boolean): FormDataConvertible {
    if (editor.isEmpty) return json || nullable ? null : '';
    return json ? (editor.getJSON() as FormDataConvertible) : editor.getHTML();
}

function isDocument(value: unknown): value is JSONContent {
    return typeof value === 'object' && value !== null && !Array.isArray(value) && 'type' in value;
}

function isSame(a: FormDataConvertible, b: FormDataConvertible) {
    return a === b || (typeof a === 'object' && typeof b === 'object' && JSON.stringify(a) === JSON.stringify(b));
}
