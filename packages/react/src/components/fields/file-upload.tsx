import {
    avatarClass,
    type FieldProps,
    type FileDetails,
    type FileUpload,
    type FormStore,
    type UploadTarget,
    formatKilobytes,
    initials,
} from '@halogenhq/core';
import { canShow, type FileItemValue } from '@halogenhq/core/files';
import { filesOf, forgetUploaded, isWritableImage, uploadedFile, uploadToField } from '@halogenhq/core/image';
import {
    createUploadQueue,
    holdFileFocus,
    storedFileName,
    type PendingUpload,
    acceptedTypes,
} from '@halogenhq/core/upload';
import type { FormDataConvertible } from '@inertiajs/core';
import type { ImageCrop } from '@ui-sdk/react/image-cropper';
import { UserIcon, XIcon } from 'lucide-react';
import { Fragment, useId, useState } from 'react';
import { flushSync } from 'react-dom';
import { Suspense } from '@/components/suspense';
import { FileDropZone } from '@/components/fields/file-drop-zone';
import { FileItem, PendingItem } from '@/components/fields/file-items';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { SortableButtons, SortableHandle, SortableInstructions, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
const ImageEditor = lazyExport(() => import('@/components/fields/image-editor'), 'ImageEditor');

type Props = FieldProps<FileUpload> & {
    // The uploads' tokens bind to it. Without it, the field uploads nothing.
    target?: UploadTarget;
    // The field's name, or in a repeater's items, as `speakers.photo`.
    path?: string;
    // The record's files, by path: the URLs that show them, those that download them and, of an openable field, what
    // the viewer shows of each.
    urls?: Record<string, string>;
    downloadUrls?: Record<string, string>;
    details?: Record<string, FileDetails>;
    // The value of the field that `fileNamesField` names: the names that the stored files had, by path.
    names?: unknown;
    // Whose picture it is, whose initials an empty avatar shows.
    person?: string;
    // The form that holds the field's uploads, and those of them on their way or failed.
    store?: FormStore;
    uploads?: readonly PendingUpload[];
};

// Waits for the user to crop it in the image editor before it uploads.
type Editing = { key: number; file: File };

const NONE: PendingUpload[] = [];

let nextKey = 0;

// Each file uploads on its own to `{panel}/uploads` for `target`, and the field's value takes the token that it
// answers. An image goes through `prepareImage` first, after the image editor when the field has one. The form doesn't
// save while a file uploads.
export function FileUploadField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { target, path, urls, downloadUrls, details, names, person, store, uploads: pending = NONE } = props;
    const { name, readOnly, multiple, reorderable, image, avatar, acceptedFileTypes, maxSize, minFiles, maxFiles } =
        component;
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [queue] = useState(() => createUploadQueue(component.maxParallelUploads ?? Infinity));
    const [editing, setEditing] = useState<Editing[]>([]);
    const values = filesOf(value);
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

    const items: FileItemValue[] = values.map((item) => ({
        value: item,
        label: uploadedFile(item)?.name ?? storedFileName(names, item) ?? fileName(item),
        preview: previews ? (uploadedFile(item)?.preview ?? urls?.[item]) : undefined,
        downloadUrl: downloadUrls?.[item],
        file: details?.[item],
    }));
    const shown = items.flatMap(({ file }) => (file && canShow(file) ? [file] : []));
    const { opener, viewer } = useFileViewer(shown);

    const write = (next: string[]) => onChange((multiple ? next : (next[0] ?? null)) as FormDataConvertible);
    const keepFocus = (change: () => void) => {
        const giveBack = holdFileFocus(id);
        flushSync(change);
        giveBack();
    };

    const upload = (file: File, crop?: ImageCrop) => {
        if (!target || !store) return;
        void uploadToField({
            store,
            component,
            file,
            crop,
            panelPath: panel.path,
            target,
            path: path ?? name,
            queue,
            locale,
            t,
            draw: keepFocus,
        });
    };

    const add = (files: File[]) => {
        for (const file of files) {
            if (component.imageEditor && image && isWritableImage(file)) {
                setEditing((queued) => [...queued, { key: nextKey++, file }]);
            } else {
                upload(file);
            }
        }
    };
    const edited = (crop: ImageCrop | null) => {
        const [current] = editing;
        keepFocus(() => {
            setEditing((queued) => queued.slice(1));
            if (current && crop) upload(current.file, crop);
        });
    };
    const remove = (item: string) => {
        forgetUploaded(item);
        keepFocus(() => write(values.filter((candidate) => candidate !== item)));
    };

    const { imageDimensions: bounds, imageAspectRatio: ratio } = component;
    const hints = [
        maxSize != null &&
            t(multiple ? 'forms.fields.file_upload.max_size' : 'forms.fields.file_upload.max_size_one', {
                size: formatKilobytes(maxSize, locale),
            }),
        !!(multiple && minFiles) && t('forms.fields.file_upload.min_files', { count: minFiles }),
        multiple && maxFiles != null && t('forms.fields.file_upload.max_files', { count: maxFiles }),
        ratio && `${ratio.width}:${ratio.height}`,
        bounds?.minWidth != null && t('forms.fields.file_upload.min_width', { pixels: bounds.minWidth }),
        bounds?.maxWidth != null && t('forms.fields.file_upload.max_width', { pixels: bounds.maxWidth }),
        bounds?.minHeight != null && t('forms.fields.file_upload.min_height', { pixels: bounds.minHeight }),
        bounds?.maxHeight != null && t('forms.fields.file_upload.max_height', { pixels: bounds.maxHeight }),
    ].filter((hint): hint is string => !!hint);

    const zone = !locked && room > 0 && (
        <FileDropZone
            id={id}
            label={component.label}
            multiple={!!multiple}
            accept={acceptedTypes(acceptedFileTypes ?? [], !!image)}
            room={room}
            replacing={replacing}
            row={layout === 'avatar'}
            invalid={!!error}
            ariaDescribedBy={ariaDescribedBy}
            pastes={!component.withoutPasting}
            onBlur={onBlur}
            onFiles={(files) => keepFocus(() => add(files))}
            className={cn(layout === 'avatar' && 'min-w-0 flex-1')}
        >
            {hints.length > 0 && (
                <p>
                    {hints.map((hint, index) => (
                        <Fragment key={hint}>
                            {index > 0 && ' · '}
                            <span>{index > 0 ? hint : hint.charAt(0).toLocaleUpperCase(locale) + hint.slice(1)}</span>
                        </Fragment>
                    ))}
                </p>
            )}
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
                        open={item.file && canShow(item.file) ? opener(shown.indexOf(item.file)) : undefined}
                        handle={
                            sortable && (
                                <SortableHandle value={item.value} label={item.label} instructions={instructions} />
                            )
                        }
                        moves={
                            sortable &&
                            !component.withoutReorderingButtons && (
                                <SortableButtons value={item.value} label={item.label} inline={layout === 'grid'} />
                            )
                        }
                    >
                        {removable && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                data-file-remove=""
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
                            data-file-remove=""
                            aria-label={t('forms.fields.file_upload.remove', {
                                label: file.name,
                            })}
                            onClick={() => keepFocus(() => store?.dropUpload(file.key))}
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
    // The files hold no error of the field's, whose colour they would take.
    const list = (arrangement: string) => {
        const className = cn('text-foreground', arrangement);
        return sortable ? (
            <SortableList
                keys={values}
                onReorder={write}
                orientation={layout === 'grid' ? 'grid' : 'vertical'}
                render={<ul className={className} />}
            >
                {rows}
            </SortableList>
        ) : (
            <ul className={className}>{rows(values)}</ul>
        );
    };

    return (
        <>
            {layout === 'avatar' ? (
                <div className="flex items-center gap-4">
                    {listed ? (
                        list('flex flex-col gap-2')
                    ) : (
                        <span
                            aria-hidden="true"
                            className={cn(
                                'flex size-18 shrink-0 items-center justify-center rounded-full text-xl font-medium',
                                person ? avatarClass(person) : 'bg-muted text-muted-foreground',
                            )}
                        >
                            {person ? initials(person) : <UserIcon className="size-6" />}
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
            {viewer}
            {sortable && <SortableInstructions id={instructions} />}
        </>
    );
}

function fileName(path: string) {
    return path.slice(path.lastIndexOf('/') + 1);
}
