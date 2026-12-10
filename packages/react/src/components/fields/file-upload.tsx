import { errorId, type FieldProps, type FileUpload } from '@halogenhq/core';
import { createUploadQueue, storedFileName, uploadError, uploadFile, type UploadTarget } from '@halogenhq/core/upload';
import { isWritableImage, prepareImage } from '@halogenhq/core/image';
import type { FormDataConvertible } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import type { ImageCrop } from '@ui-sdk/react/image-cropper';
import { cn } from 'cn';
import {
    ArrowDownIcon,
    ArrowUpIcon,
    DownloadIcon,
    ExternalLinkIcon,
    FileIcon,
    UploadIcon,
    UserIcon,
    XIcon,
} from 'lucide-react';
import { lazy, useId, useRef, useState, type ClipboardEvent, type DragEvent, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { Field, FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
const ImageEditor = lazy(() =>
    import('@/components/fields/image-editor').then((module) => ({
        default: module.ImageEditor,
    })),
);

type Props = FieldProps<FileUpload> & {
    /** What the field's uploads are for, which their tokens bind to. Without it, the field uploads nothing. */
    target?: UploadTarget;
    /** The field's path, which an upload names: its name, or in a repeater's items, as `speakers.photo`. */
    path?: string;
    /** The URLs of the files that the record holds, by path. */
    urls?: Record<string, string>;
    /** The value of the field that `fileNamesField` names: the names that the stored files had, by path. */
    names?: unknown;
    /** Counts an upload as pending in the form store, until the returned function ends it. */
    trackUpload?: () => () => void;
};

/** A file that this page uploaded: its name, and for an image, a preview of the file itself. */
type Uploaded = { name: string; preview?: string };

/** A file that uploads now, or that failed to. */
type Pending = {
    key: number;
    name: string;
    progress: number;
    error?: string;
    controller: AbortController;
};

/** An image that waits for the user to crop it in the image editor before it uploads. */
type Editing = { key: number; file: File };

/** A file of the field's value, as it shows. */
type Item = { value: string; label: string; preview?: string; url?: string };

/** The files this page uploaded, by token, which outlive the field, as a tab or a step that hides it unmounts it. */
const uploaded = new Map<string, Uploaded>();

let nextKey = 0;

/**
 * A drop zone that uploads each file the user drops, pastes or browses for on its own, with its progress, to
 * `{panel}/uploads` for `target`, then puts the token it answers in the field's value: one path or token, or with
 * `multiple`, a list of them, which a new file joins at the start, or at the end with `appendFiles`. At most
 * `maxParallelUploads` files upload at once, and a list takes no more than `maxFiles`.
 *
 * An image goes through `prepareImage` first: with `imageEditor`, the user crops it in the image editor, which loads
 * from a chunk of its own while the file's row holds its place, and a field that crops or scales images, or that checks
 * their size or shape, uploads them upright. A file outside `minSize` and `maxSize` doesn't upload.
 *
 * The files show as a list, a grid with `panelLayout`, or for an `avatar`, one round portrait, under the names that
 * `fileNamesField` keeps, with their previews unless `withoutPreviews`: a stored file's from its URL in `urls`, and an
 * upload's from the file itself. A stored file links to its download with `downloadable`, and to a new tab with
 * `openable`. Each file has a button that removes it, unless `withoutDeleting`. In a `reorderable` list, the user
 * drags a file by its handle, or moves it with the handle's keys, which screen readers announce, and with
 * `reorderableWithButtons`, with buttons too. The form doesn't save while a file uploads.
 */
export function FileUploadField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { target, path, urls, names, trackUpload } = props;
    const { name, readOnly, multiple, reorderable, image, avatar, acceptedFileTypes, minSize, maxSize, maxFiles } =
        component;
    const { panel } = usePage().props;
    const t = useTranslator();
    const [queue] = useState(() => createUploadQueue(component.maxParallelUploads ?? Infinity));
    const [pending, setPending] = useState<Pending[]>([]);
    const [editing, setEditing] = useState<Editing[]>([]);
    const values = toValues(value);
    // The latest value, which an upload that ends after another writes on.
    const latest = useRef(values);
    latest.current = values;
    const locked = disabled || !!readOnly || !target;
    const removable = !locked && !component.withoutDeleting;
    const previews = !!image && !component.withoutPreviews;
    const taken = values.length + pending.filter((file) => !file.error).length + editing.length;
    const room = multiple ? (maxFiles ?? Infinity) - taken : component.withoutDeleting ? 1 : 1 - taken;
    const layout = avatar ? 'avatar' : (component.panelLayout ?? 'list');
    const sortable = !locked && !!reorderable && !!multiple;
    const instructions = useId();

    const items: Item[] = values.map((item) => ({
        value: item,
        label: uploaded.get(item)?.name ?? storedFileName(names, item) ?? fileName(item),
        preview: previews ? (uploaded.get(item)?.preview ?? urls?.[item]) : undefined,
        url: urls?.[item],
    }));

    const write = (next: string[]) => {
        latest.current = next;
        onChange((multiple ? next : (next[0] ?? null)) as FormDataConvertible);
    };
    const update = (key: number, change: Partial<Pending>) =>
        setPending((files) => files.map((file) => (file.key === key ? { ...file, ...change } : file)));
    const dismiss = (key: number) => setPending((files) => files.filter((file) => file.key !== key));

    const upload = async (file: File, crop?: ImageCrop) => {
        if (!target) return;
        const key = nextKey++;
        const controller = new AbortController();
        setPending((files) => [...files, { key, name: file.name, progress: 0, controller }]);
        const end = trackUpload?.();
        try {
            const prepared = await prepareImage(file, component, crop);
            const problem = sizeProblem(prepared, minSize, maxSize);
            if (problem) {
                update(key, { error: t(problem.message, { size: problem.size }) });
                return;
            }
            const token = await queue(() =>
                uploadFile({
                    panelPath: panel.path,
                    target,
                    field: path ?? name,
                    file: prepared,
                    signal: controller.signal,
                    onProgress: (progress) => update(key, { progress }),
                }),
            );
            const preview = prepared.type.startsWith('image/') ? URL.createObjectURL(prepared) : undefined;
            uploaded.set(token, { name: file.name, preview });
            dismiss(key);
            if (!multiple) write([token]);
            else write(component.appendFiles ? [...latest.current, token] : [token, ...latest.current]);
        } catch (failure) {
            if (!controller.signal.aborted) {
                update(key, {
                    error: uploadError(failure) ?? t('forms.fields.file_upload.failed'),
                });
            }
        } finally {
            end?.();
        }
    };

    const add = (files: File[]) => {
        for (const file of files.slice(0, Math.max(room, 0))) {
            if (component.imageEditor && image && isWritableImage(file)) {
                setEditing((queued) => [...queued, { key: nextKey++, file }]);
            } else {
                void upload(file);
            }
        }
    };
    const edited = (crop: ImageCrop | null) => {
        const [current] = editing;
        setEditing((queued) => queued.slice(1));
        if (current && crop) void upload(current.file, crop);
    };
    const remove = (item: string) => {
        const preview = uploaded.get(item)?.preview;
        if (preview) URL.revokeObjectURL(preview);
        uploaded.delete(item);
        write(values.filter((candidate) => candidate !== item));
    };
    const move = (from: number, to: number) => {
        const next = [...values];
        next.splice(to, 0, ...next.splice(from, 1));
        write(next);
    };

    const hints = [
        maxSize != null && t('forms.fields.file_upload.max_size', { size: maxSize }),
        multiple && maxFiles != null && t('forms.fields.file_upload.max_files', { count: maxFiles }),
    ].filter((hint): hint is string => !!hint);

    const zone = !locked && room > 0 && (
        <FileDropZone
            id={id}
            name={name}
            multiple={!!multiple}
            accept={accepted(acceptedFileTypes ?? [], !!image)}
            invalid={!!error}
            ariaDescribedBy={ariaDescribedBy}
            pastes={!component.withoutPasting}
            onBlur={onBlur}
            onFiles={add}
            className={cn(layout === 'avatar' && 'flex-1')}
        >
            {hints.map((hint) => (
                <p key={hint}>{hint}</p>
            ))}
        </FileDropZone>
    );

    const rows = (order: string[]) => (
        <>
            {order.map((value) => {
                const index = values.indexOf(value);
                const item = items[index];
                if (!item) return null;
                return (
                    <FileItem
                        key={item.value}
                        item={item}
                        layout={layout}
                        component={component}
                        handle={
                            sortable && (
                                <SortableHandle value={item.value} label={item.label} instructions={instructions} />
                            )
                        }
                    >
                        {sortable && component.reorderableWithButtons && (
                            <>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon-sm"
                                    disabled={index === 0}
                                    aria-label={t('forms.fields.file_upload.move_up', {
                                        label: item.label,
                                    })}
                                    onClick={() => move(index, index - 1)}
                                >
                                    <ArrowUpIcon aria-hidden="true" />
                                </Button>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon-sm"
                                    disabled={index === items.length - 1}
                                    aria-label={t('forms.fields.file_upload.move_down', {
                                        label: item.label,
                                    })}
                                    onClick={() => move(index, index + 1)}
                                >
                                    <ArrowDownIcon aria-hidden="true" />
                                </Button>
                            </>
                        )}
                        {removable && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                aria-label={t('forms.fields.file_upload.remove', {
                                    label: item.label,
                                })}
                                onClick={() => remove(item.value)}
                            >
                                <XIcon aria-hidden="true" />
                            </Button>
                        )}
                    </FileItem>
                );
            })}
            {editing.map(({ key, file }) => (
                <PendingItem key={key} name={file.name} layout={layout}>
                    <span role="status" className="text-sm text-muted-foreground">
                        {t('forms.fields.file_upload.editing', { label: file.name })}
                    </span>
                </PendingItem>
            ))}
            {pending.map((file) => (
                <PendingItem
                    key={file.key}
                    name={file.name}
                    layout={layout}
                    action={
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.file_upload.remove', {
                                label: file.name,
                            })}
                            onClick={() => {
                                file.controller.abort();
                                dismiss(file.key);
                            }}
                        >
                            <XIcon aria-hidden="true" />
                        </Button>
                    }
                >
                    {file.error ? (
                        <span role="alert" className="text-sm text-destructive">
                            {file.error}
                        </span>
                    ) : (
                        <div
                            role="progressbar"
                            aria-label={t('forms.fields.file_upload.uploading', {
                                label: file.name,
                            })}
                            aria-valuemin={0}
                            aria-valuemax={100}
                            aria-valuenow={file.progress}
                            className="h-1.5 overflow-hidden rounded-full bg-muted"
                        >
                            <div
                                className="h-full bg-primary transition-[width]"
                                style={{ width: `${file.progress}%` }}
                            />
                        </div>
                    )}
                </PendingItem>
            ))}
        </>
    );
    const listed = items.length > 0 || pending.length > 0 || editing.length > 0;
    const list = (className: string) =>
        sortable ? (
            <SortableList
                keys={values}
                onReorder={write}
                labelOf={(key) => items[values.indexOf(key)]?.label ?? key}
                orientation={layout === 'grid' ? 'grid' : 'vertical'}
                render={<ul className={className} />}
            >
                {rows}
            </SortableList>
        ) : (
            <ul className={className}>{rows(values)}</ul>
        );

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {layout === 'avatar' ? (
                <div className="flex flex-wrap items-start gap-4">
                    {listed ? (
                        list('flex flex-col gap-2')
                    ) : (
                        <span className="flex size-24 shrink-0 items-center justify-center rounded-full bg-muted">
                            <UserIcon aria-hidden="true" className="size-8 text-muted-foreground" />
                        </span>
                    )}
                    {zone}
                </div>
            ) : (
                <>
                    {listed &&
                        list(
                            layout === 'grid'
                                ? 'grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4'
                                : 'flex flex-col gap-2',
                        )}
                    {zone}
                </>
            )}
            {editing[0] && (
                <Suspense fallback={null}>
                    <ImageEditor key={editing[0].key} file={editing[0].file} component={component} onDone={edited} />
                </Suspense>
            )}
            {sortable && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

type DropZoneProps = {
    /** The id of the browse button, which the field's label names. */
    id: string;
    /** The file input's name. */
    name: string;
    multiple: boolean;
    /** The file picker's `accept` (see `accepted`). */
    accept?: string;
    invalid?: boolean;
    ariaDescribedBy?: string;
    /** Whether a file pasted while the zone holds the focus counts as dropped. */
    pastes?: boolean;
    onBlur?: () => void;
    /** Called with the files that the user dropped, pasted or picked, one at most without `multiple`. */
    onFiles: (files: File[]) => void;
    className?: string;
    /** What the zone says below its call to drop, such as the largest size. */
    children?: ReactNode;
};

/**
 * A zone that takes files: dropped on it, pasted into it while its browse button has the focus, or picked through the
 * browse button's file picker. It hands them to `onFiles` and uploads nothing itself, so any field that takes files can
 * use it.
 */
export function FileDropZone({
    id,
    name,
    multiple,
    accept,
    invalid,
    ariaDescribedBy,
    pastes = true,
    onBlur,
    onFiles,
    className,
    children,
}: DropZoneProps) {
    const t = useTranslator();
    const input = useRef<HTMLInputElement>(null);
    const [dragging, setDragging] = useState(false);
    const take = (files: FileList | null | undefined) => {
        const chosen = Array.from(files ?? []);
        if (chosen.length > 0) onFiles(multiple ? chosen : chosen.slice(0, 1));
    };
    const onDrop = (event: DragEvent) => {
        event.preventDefault();
        setDragging(false);
        take(event.dataTransfer.files);
    };
    const onPaste = (event: ClipboardEvent) => {
        if (!pastes || event.clipboardData.files.length === 0) return;
        event.preventDefault();
        take(event.clipboardData.files);
    };
    return (
        <div
            onDragOver={(event) => {
                event.preventDefault();
                setDragging(true);
            }}
            onDragLeave={() => setDragging(false)}
            onDrop={onDrop}
            onPaste={onPaste}
            className={cn(
                'flex flex-col items-center gap-1 rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground',
                dragging && 'border-primary bg-primary/5',
                invalid && 'border-destructive',
                className,
            )}
        >
            <UploadIcon aria-hidden="true" className="size-5" />
            <p>
                {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}{' '}
                <Button
                    id={id}
                    type="button"
                    variant="link"
                    className="h-auto p-0 text-primary-text"
                    aria-invalid={invalid}
                    aria-describedby={ariaDescribedBy}
                    onClick={() => input.current?.click()}
                    onBlur={onBlur}
                >
                    {t('forms.fields.file_upload.browse')}
                </Button>
            </p>
            {children}
            <input
                ref={input}
                type="file"
                hidden
                tabIndex={-1}
                name={name}
                multiple={multiple}
                accept={accept}
                onChange={(event) => {
                    take(event.target.files);
                    event.target.value = '';
                }}
            />
        </div>
    );
}

type ItemProps = {
    item: Item;
    layout: string;
    component: FileUpload;
    handle?: ReactNode;
    children: ReactNode;
};

/**
 * A file of the value, with its preview, its name, its links and the buttons that `children` give. With a `handle`,
 * it is an item of the field's sortable list, which the handle moves.
 */
function FileItem({ item, layout, component, handle, children }: ItemProps) {
    const t = useTranslator();
    const links = item.url && (
        <>
            {component.downloadable && (
                <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('forms.fields.file_upload.download', {
                        label: item.label,
                    })}
                    render={<a href={item.url} download={item.label} />}
                >
                    <DownloadIcon aria-hidden="true" />
                </Button>
            )}
            {component.openable && (
                <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('forms.fields.file_upload.open', { label: item.label })}
                    render={<a href={item.url} target="_blank" rel="noopener noreferrer" />}
                >
                    <ExternalLinkIcon aria-hidden="true" />
                </Button>
            )}
        </>
    );
    const row = (className: string, content: ReactNode) =>
        handle ? (
            <SortableItem value={item.value} className={className} render={<li />}>
                {content}
            </SortableItem>
        ) : (
            <li className={className}>{content}</li>
        );
    if (layout === 'avatar') {
        return row(
            'flex flex-col items-center gap-2',
            <>
                <Thumbnail preview={item.preview} className="size-24 rounded-full" />
                <span className="sr-only">{item.label}</span>
                <div className="flex items-center gap-1">
                    {handle}
                    {links}
                    {children}
                </div>
            </>,
        );
    }
    if (layout === 'grid') {
        return row(
            'flex min-w-0 flex-col overflow-hidden rounded-md border bg-background',
            <>
                <Thumbnail preview={item.preview} className="aspect-square w-full rounded-none" />
                <div className={cn('flex items-center gap-1 p-1', handle ? 'ps-1' : 'ps-2')}>
                    {handle}
                    <span className="min-w-0 flex-1 truncate text-sm">{item.label}</span>
                    {links}
                    {children}
                </div>
            </>,
        );
    }
    return row(
        'flex items-center gap-3 rounded-md border bg-background p-2',
        <>
            {handle}
            <Thumbnail preview={item.preview} />
            <span className="min-w-0 flex-1 truncate text-sm">{item.label}</span>
            {links}
            {children}
        </>,
    );
}

type PendingProps = {
    name: string;
    layout: string;
    action?: ReactNode;
    children: ReactNode;
};

/** A file on its way: one that waits for the image editor, uploads or failed to, with its state in `children`. */
function PendingItem({ name, layout, action, children }: PendingProps) {
    return (
        <li
            className={cn(
                'flex items-center gap-3 rounded-md border bg-background p-2',
                layout === 'grid' && 'min-w-0 flex-col items-stretch',
            )}
        >
            {layout === 'grid' ? (
                <Thumbnail className="aspect-square h-auto w-full" />
            ) : (
                <Thumbnail className={cn(layout === 'avatar' && 'size-24 rounded-full')} />
            )}
            <div className="flex min-w-0 flex-1 items-center gap-1">
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                    <span className="truncate text-sm">{name}</span>
                    {children}
                </div>
                {action}
            </div>
        </li>
    );
}

function Thumbnail({ preview, className }: { preview?: string; className?: string }) {
    if (preview) {
        return <img src={preview} alt="" className={cn('size-10 shrink-0 rounded object-cover', className)} />;
    }
    return (
        <span className={cn('flex size-10 shrink-0 items-center justify-center rounded bg-muted', className)}>
            <FileIcon aria-hidden="true" className="size-4 text-muted-foreground" />
        </span>
    );
}

/** What's wrong with the size of a file that the field would upload, as the message that says it. */
function sizeProblem(file: File, minSize?: number | null, maxSize?: number | null) {
    if (maxSize != null && file.size > maxSize * 1024) {
        return {
            message: 'forms.fields.file_upload.too_large',
            size: maxSize,
        } as const;
    }
    if (minSize != null && file.size < minSize * 1024) {
        return {
            message: 'forms.fields.file_upload.too_small',
            size: minSize,
        } as const;
    }
    return undefined;
}

/** The paths and tokens of a field's value. */
function toValues(value: FormDataConvertible): string[] {
    if (Array.isArray(value)) return value.filter((item): item is string => typeof item === 'string');
    return typeof value === 'string' && value !== '' ? [value] : [];
}

/** The last segment of a stored file's path, which names it. */
function fileName(path: string) {
    return path.slice(path.lastIndexOf('/') + 1);
}

/** The picker's `accept`: the field's MIME types, and its extensions with their dot, or any image. */
export function accepted(types: string[], image: boolean) {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}
