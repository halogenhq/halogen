import { errorId, type FieldProps, type FileUpload, type UploadTarget } from '@halogenhq/core';
import { createUploadQueue, storedFileName, uploadError, uploadFile } from '@halogenhq/core/upload';
import { isWritableImage, prepareImage } from '@halogenhq/core/image';
import type { FormDataConvertible } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import type { ImageCrop } from '@ui-sdk/react/image-cropper';
import { ArrowDownIcon, ArrowUpIcon, UserIcon, XIcon } from 'lucide-react';
import { useId, useLayoutEffect, useRef, useState } from 'react';
import { Suspense } from '@/components/suspense';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { accepted, FileDropZone } from '@/components/fields/file-drop-zone';
import { FileItem, type Item, PendingItem } from '@/components/fields/file-items';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { SortableHandle, SortableInstructions, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
const ImageEditor = lazyExport(() => import('@/components/fields/image-editor'), 'ImageEditor');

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

/** The files this page uploaded, by token, which outlive the field, as a tab or a step that hides it unmounts it. */
const uploaded = new Map<string, Uploaded>();

let nextKey = 0;

/**
 * UI SDK's File Input as a drop zone that uploads each file the user drops, pastes or browses for on its own, with its
 * progress, to `{panel}/uploads` for `target`, then puts the token it answers in the field's value: one path or token,
 * which a new file replaces, or with `multiple`, a list of them, which a new file joins at the start, or at the end
 * with `appendFiles`. At most `maxParallelUploads` files upload at once, and a list takes no more than `maxFiles`.
 * File Input refuses a file of another type, or one past the count, and says why; its hint says the largest size and
 * the image's bounds and shape the field asks for.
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
    useLayoutEffect(() => {
        latest.current = values;
    });
    const locked = disabled || !!readOnly || !target;
    const removable = !locked && !component.withoutDeleting;
    const previews = !!image && !component.withoutPreviews;
    const coming = pending.filter((file) => !file.error).length + editing.length;
    // A single file that the field holds is replaced by the next, which the zone takes while none is on its way.
    const room = multiple ? (maxFiles ?? Infinity) - values.length - coming : 1 - coming;
    const replacing = !multiple && values.length > 0;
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
        for (const file of files) {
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

    const { imageDimensions: bounds, imageAspectRatio: ratio } = component;
    const hints = [
        maxSize != null &&
            t(multiple ? 'forms.fields.file_upload.max_size' : 'forms.fields.file_upload.max_size_one', {
                size: maxSize,
            }),
        multiple && maxFiles != null && t('forms.fields.file_upload.max_files', { count: maxFiles }),
        ratio && t('forms.fields.file_upload.aspect_ratio', { ratio: `${ratio.width}:${ratio.height}` }),
        bounds?.minWidth != null && t('forms.fields.file_upload.min_width', { pixels: bounds.minWidth }),
        bounds?.maxWidth != null && t('forms.fields.file_upload.max_width', { pixels: bounds.maxWidth }),
        bounds?.minHeight != null && t('forms.fields.file_upload.min_height', { pixels: bounds.minHeight }),
        bounds?.maxHeight != null && t('forms.fields.file_upload.max_height', { pixels: bounds.maxHeight }),
    ].filter((hint): hint is string => !!hint);

    const zone = !locked && room > 0 && (
        <FileDropZone
            id={id}
            multiple={!!multiple}
            accept={accepted(acceptedFileTypes ?? [], !!image)}
            room={room}
            replacing={replacing}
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
                        <ProgressBar
                            value={file.progress}
                            label={t('forms.fields.file_upload.uploading', { label: file.name })}
                        />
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
                <div className="flex flex-wrap items-center gap-4">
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
