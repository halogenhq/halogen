import { HttpResponseError, type FormDataConvertible } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { ArrowDownIcon, ArrowUpIcon, FileIcon, UploadIcon, XIcon } from 'lucide-react';
import { useRef, useState, type DragEvent } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, FileUpload } from '@/types';

type Props = FieldProps<FileUpload> & {
    /** The slug of the resource whose form holds the field, which the upload names. */
    resource?: string;
    /** The URLs of the files that the record holds, by path. */
    urls?: Record<string, string>;
    /** Counts an upload as pending in the form store, until the returned function ends it. */
    trackUpload?: () => () => void;
};

/** A file that this page uploaded: its name, and for an image, a preview of the file itself. */
type Uploaded = { name: string; preview?: string };

/** A file that uploads now, or that failed to. */
type Pending = { key: number; name: string; progress: number; error?: string; controller: AbortController };

/** The files this page uploaded, by token, which outlive the field, as a tab or a step that hides it unmounts it. */
const uploaded = new Map<string, Uploaded>();

let nextKey = 0;

/**
 * A drop zone that uploads each file the user drops or browses for on its own, with its progress, to
 * `{panel}/uploads`, then puts the token it answers in the field's value: one path or token, or with `multiple`, a
 * list of them. The files show with their names, an image's with its preview: a file the record holds from its URL in
 * `urls`, and an upload from the file itself. Each file has a button that removes it, and in a `reorderable` list,
 * buttons that move it. A file larger than `maxSize` doesn't upload. The form doesn't save while a file uploads.
 */
export function FileUploadField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled, resource, urls, trackUpload } =
        props;
    const { name, helperText, readOnly, multiple, reorderable, image, acceptedFileTypes, maxSize } = component;
    const { panel } = usePage().props;
    const t = useTranslator();
    const input = useRef<HTMLInputElement>(null);
    const [pending, setPending] = useState<Pending[]>([]);
    const [dragging, setDragging] = useState(false);
    const items = toItems(value);
    // The latest value, which an upload that ends after another writes on.
    const latest = useRef(items);
    latest.current = items;
    const locked = disabled || !!readOnly;
    const full = !multiple && (items.length > 0 || pending.some((file) => !file.error));

    const write = (next: string[]) => {
        latest.current = next;
        onChange((multiple ? next : (next[0] ?? null)) as FormDataConvertible);
    };
    const update = (key: number, change: Partial<Pending>) =>
        setPending((files) => files.map((file) => (file.key === key ? { ...file, ...change } : file)));
    const dismiss = (key: number) => setPending((files) => files.filter((file) => file.key !== key));

    const upload = async (file: File) => {
        const key = nextKey++;
        const controller = new AbortController();
        if (maxSize != null && file.size > maxSize * 1024) {
            const tooLarge = t('forms.fields.file_upload.too_large', { size: maxSize });
            setPending((files) => [...files, { key, name: file.name, progress: 0, error: tooLarge, controller }]);
            return;
        }
        setPending((files) => [...files, { key, name: file.name, progress: 0, controller }]);
        const end = trackUpload?.();
        const data = new FormData();
        data.append('resource', resource ?? '');
        data.append('field', name);
        data.append('file', file);
        try {
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            const response = await http.getClient().request({
                method: 'post',
                url: `${panel.path}/uploads`,
                data,
                headers: { Accept: 'application/json' },
                signal: controller.signal,
                onUploadProgress: (event) => update(key, { progress: progressOf(event.loaded, event.total) }),
            });
            const { token } = JSON.parse(response.data) as { token: string };
            uploaded.set(token, { name: file.name, preview: isImage(file) ? URL.createObjectURL(file) : undefined });
            dismiss(key);
            write(multiple ? [...latest.current, token] : [token]);
        } catch (failure) {
            if (!controller.signal.aborted) {
                update(key, { error: uploadError(failure) ?? t('forms.fields.file_upload.failed') });
            }
        } finally {
            end?.();
        }
    };

    const add = (files: FileList | null) => {
        const chosen = Array.from(files ?? []);
        for (const file of multiple ? chosen : chosen.slice(0, 1)) void upload(file);
    };
    const remove = (item: string) => {
        const preview = uploaded.get(item)?.preview;
        if (preview) URL.revokeObjectURL(preview);
        uploaded.delete(item);
        write(items.filter((candidate) => candidate !== item));
    };
    const move = (from: number, to: number) => {
        const next = [...items];
        next.splice(to, 0, ...next.splice(from, 1));
        write(next);
    };
    const onDrop = (event: DragEvent) => {
        event.preventDefault();
        setDragging(false);
        if (!locked && !full) add(event.dataTransfer.files);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {(items.length > 0 || pending.length > 0) && (
                <ul className="flex flex-col gap-2">
                    {items.map((item, index) => {
                        const label = uploaded.get(item)?.name ?? fileName(item);
                        const preview = image ? (uploaded.get(item)?.preview ?? urls?.[item]) : undefined;
                        return (
                            <li key={item} className="flex items-center gap-3 rounded-md border bg-background p-2">
                                <Thumbnail preview={preview} />
                                <span className="min-w-0 flex-1 truncate text-sm">{label}</span>
                                {!locked && reorderable && multiple && (
                                    <>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            disabled={index === 0}
                                            aria-label={t('forms.fields.file_upload.move_up', { label })}
                                            onClick={() => move(index, index - 1)}
                                        >
                                            <ArrowUpIcon aria-hidden="true" />
                                        </Button>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            disabled={index === items.length - 1}
                                            aria-label={t('forms.fields.file_upload.move_down', { label })}
                                            onClick={() => move(index, index + 1)}
                                        >
                                            <ArrowDownIcon aria-hidden="true" />
                                        </Button>
                                    </>
                                )}
                                {!locked && (
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon-sm"
                                        aria-label={t('forms.fields.file_upload.remove', { label })}
                                        onClick={() => remove(item)}
                                    >
                                        <XIcon aria-hidden="true" />
                                    </Button>
                                )}
                            </li>
                        );
                    })}
                    {pending.map((file) => (
                        <li key={file.key} className="flex items-center gap-3 rounded-md border bg-background p-2">
                            <Thumbnail />
                            <div className="flex min-w-0 flex-1 flex-col gap-1">
                                <span className="truncate text-sm">{file.name}</span>
                                {file.error ? (
                                    <span role="alert" className="text-sm text-destructive">
                                        {file.error}
                                    </span>
                                ) : (
                                    <div
                                        role="progressbar"
                                        aria-label={t('forms.fields.file_upload.uploading', { label: file.name })}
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
                            </div>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                aria-label={t('forms.fields.file_upload.remove', { label: file.name })}
                                onClick={() => {
                                    file.controller.abort();
                                    dismiss(file.key);
                                }}
                            >
                                <XIcon aria-hidden="true" />
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
            {!locked && !full && (
                <div
                    onDragOver={(event) => {
                        event.preventDefault();
                        setDragging(true);
                    }}
                    onDragLeave={() => setDragging(false)}
                    onDrop={onDrop}
                    className={cn(
                        'flex flex-col items-center gap-1 rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground',
                        dragging && 'border-primary bg-primary/5',
                        error && 'border-destructive',
                    )}
                >
                    <UploadIcon aria-hidden="true" className="size-5" />
                    <p>
                        {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}{' '}
                        <Button
                            id={id}
                            type="button"
                            variant="link"
                            className="h-auto p-0"
                            aria-invalid={!!error}
                            aria-describedby={ariaDescribedBy}
                            onClick={() => input.current?.click()}
                            onBlur={onBlur}
                        >
                            {t('forms.fields.file_upload.browse')}
                        </Button>
                    </p>
                    {maxSize != null && <p>{t('forms.fields.file_upload.max_size', { size: maxSize })}</p>}
                    <input
                        ref={input}
                        type="file"
                        hidden
                        tabIndex={-1}
                        name={name}
                        multiple={!!multiple}
                        accept={accepted(acceptedFileTypes ?? [], !!image)}
                        onChange={(event) => {
                            add(event.target.files);
                            event.target.value = '';
                        }}
                    />
                </div>
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

function Thumbnail({ preview }: { preview?: string }) {
    if (preview) return <img src={preview} alt="" className="size-10 shrink-0 rounded object-cover" />;
    return (
        <span className="flex size-10 shrink-0 items-center justify-center rounded bg-muted">
            <FileIcon aria-hidden="true" className="size-4 text-muted-foreground" />
        </span>
    );
}

/** The paths and tokens of a field's value. */
function toItems(value: FormDataConvertible): string[] {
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

/** The percentage of a file that has uploaded. */
function progressOf(loaded: number, total: number | undefined) {
    return total ? Math.round((loaded / total) * 100) : 0;
}

function isImage(file: File) {
    return file.type.startsWith('image/');
}

/** The server's message for an upload that it rejected, such as one that its rules don't take. */
function uploadError(failure: unknown): string | undefined {
    if (!(failure instanceof HttpResponseError)) return undefined;
    try {
        const body = JSON.parse(failure.response.data) as { message?: string; errors?: Record<string, string[]> };
        return body.errors?.file?.[0] ?? body.message;
    } catch {
        return undefined;
    }
}
