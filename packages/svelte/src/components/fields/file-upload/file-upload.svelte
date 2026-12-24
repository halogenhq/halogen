<script module lang="ts">
    import { formatKilobytes, type FileUpload, type UploadTarget } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { lazyPart } from '@/lib/lazy';

    // The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
    const ImageEditor = lazyPart(() => import('./image-editor.svelte'), 'ImageEditor');

    // By token, with the name of the file and an image's preview, of the file itself. They outlive the field, as a tab
    // or a step that hides it unmounts it.
    const uploaded = new Map<string, { name: string; preview?: string }>();

    let nextKey = 0;

    function sizeProblem(file: File, { minSize, maxSize }: FileUpload) {
        if (maxSize != null && file.size > maxSize * 1024) {
            return { message: 'forms.fields.file_upload.too_large', size: maxSize } as const;
        }
        if (minSize != null && file.size < minSize * 1024) {
            return { message: 'forms.fields.file_upload.too_small', size: minSize } as const;
        }
        return undefined;
    }

    function toValues(value: FormDataConvertible): string[] {
        if (Array.isArray(value)) return value.filter((item): item is string => typeof item === 'string');
        return typeof value === 'string' && value !== '' ? [value] : [];
    }

    const fileName = (path: string) => path.slice(path.lastIndexOf('/') + 1);
</script>

<script lang="ts">
    import { avatarClass, errorId, initials, type FieldProps, type FileDetails } from '@halogenhq/core';
    import { canShow } from '@halogenhq/core/files';
    import { isWritableImage, prepareImage } from '@halogenhq/core/image';
    import { createUploadQueue, storedFileName, uploadError, uploadFile } from '@halogenhq/core/upload';
    import UserIcon from '@lucide/svelte/icons/user';
    import type { ImageCrop } from '@ui-sdk/svelte/image-cropper';
    import { untrack } from 'svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import FileDropZone, { accepted } from '@/components/fields/file-drop-zone.svelte';
    import { SortableInstructions } from '@/components/fields/sortable';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import FileHints from './file-hints.svelte';
    import FileList from './file-list.svelte';
    import type { Editing, FileItemValue, Pending } from './files';

    // Each file uploads on its own to `{panel}/uploads` for `target`, and the field's value takes the token that it
    // answers. An image goes through `prepareImage` first, after the image editor when the field has one. The form
    // doesn't save while a file uploads.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        target,
        path,
        urls,
        downloadUrls,
        details,
        names,
        person,
        trackUpload,
    }: FieldProps<FileUpload> & {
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
        // The form doesn't save until the returned function ends the upload.
        trackUpload?: () => () => void;
    } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const queue = untrack(() => createUploadQueue(component.maxParallelUploads ?? Infinity));
    const instructions = $props.id();
    let pending = $state.raw<Pending[]>([]);
    let editing = $state.raw<Editing[]>([]);
    const values = $derived(toValues(value));
    // The latest value, which an upload that ends after another writes on, or after a hidden tab unmounts the field.
    let latest = untrack(() => values);
    $effect.pre(() => {
        latest = values;
    });

    const locked = $derived(disabled || !!component.readOnly || !target);
    const removable = $derived(!locked && !component.withoutDeleting);
    const previews = $derived(!!component.image && !component.withoutPreviews);
    // A single file that the field holds is replaced by the next, which the zone takes while none is on its way.
    const room = $derived.by(() => {
        const coming = pending.filter((file) => !file.error).length + editing.length;
        return component.multiple ? (component.maxFiles ?? Infinity) - values.length - coming : 1 - coming;
    });
    const layout = $derived(component.avatar ? 'avatar' : (component.panelLayout ?? 'list'));
    const sortable = $derived(!locked && !!component.reorderable && !!component.multiple);

    const items = $derived(
        values.map((item): FileItemValue => {
            const known = uploaded.get(item);
            return {
                value: item,
                label: known?.name ?? storedFileName(names, item) ?? fileName(item),
                preview: previews ? (known?.preview ?? urls?.[item]) : undefined,
                downloadUrl: downloadUrls?.[item],
                file: details?.[item],
            };
        }),
    );
    const shown = $derived(items.flatMap(({ file }) => (file && canShow(file) ? [file] : [])));
    const viewer = useFileViewer(() => shown);
    const openerOf = ({ file }: FileItemValue) =>
        file && canShow(file) ? viewer.opener(shown.indexOf(file)) : undefined;

    function write(next: string[]) {
        latest = next;
        onChange((component.multiple ? next : (next[0] ?? null)) as FormDataConvertible);
    }
    function update(key: number, change: Partial<Pending>) {
        pending = pending.map((file) => (file.key === key ? { ...file, ...change } : file));
    }
    function dismiss(key: number) {
        pending = pending.filter((file) => file.key !== key);
    }
    function cancel(file: Pending) {
        file.controller.abort();
        dismiss(file.key);
    }

    async function upload(file: File, crop?: ImageCrop) {
        const uploadsTo = target;
        if (!uploadsTo) return;
        const key = nextKey++;
        const controller = new AbortController();
        // A single file takes the place of one that the field refused too.
        const kept = component.multiple ? pending : pending.filter((other) => !other.error);
        pending = [...kept, { key, name: file.name, progress: 0, controller }];
        const end = trackUpload?.();
        try {
            const prepared = await prepareImage(file, component, crop);
            const problem = sizeProblem(prepared, component);
            if (problem) {
                update(key, { error: t(problem.message, { size: formatKilobytes(problem.size, locale.current) }) });
                return;
            }
            const token = await queue(() =>
                uploadFile({
                    panelPath: panel.current.path,
                    target: uploadsTo,
                    field: path ?? component.name,
                    file: prepared,
                    signal: controller.signal,
                    onProgress: (progress) => update(key, { progress }),
                }),
            );
            const preview = prepared.type.startsWith('image/') ? URL.createObjectURL(prepared) : undefined;
            uploaded.set(token, { name: file.name, preview });
            dismiss(key);
            if (!component.multiple) write([token]);
            else write(component.appendFiles ? [...latest, token] : [token, ...latest]);
        } catch (failure) {
            if (!controller.signal.aborted) {
                update(key, { error: uploadError(failure) ?? t('forms.fields.file_upload.failed') });
            }
        } finally {
            end?.();
        }
    }

    function add(files: File[]) {
        for (const file of files) {
            if (component.imageEditor && component.image && isWritableImage(file)) {
                editing = [...editing, { key: nextKey++, file }];
            } else {
                void upload(file);
            }
        }
    }
    function edited(crop: ImageCrop | null) {
        const [current, ...rest] = editing;
        editing = rest;
        if (current && crop) void upload(current.file, crop);
    }
    function remove(item: string) {
        const preview = uploaded.get(item)?.preview;
        if (preview) URL.revokeObjectURL(preview);
        uploaded.delete(item);
        write(values.filter((candidate) => candidate !== item));
    }

    const hinted = $derived.by(() => {
        const { maxSize, multiple, maxFiles, imageAspectRatio, imageDimensions: bounds } = component;
        return (
            maxSize != null ||
            (multiple && maxFiles != null) ||
            !!imageAspectRatio ||
            [bounds?.minWidth, bounds?.maxWidth, bounds?.minHeight, bounds?.maxHeight].some((bound) => bound != null)
        );
    });
    const listed = $derived(items.length > 0 || pending.length > 0 || editing.length > 0);
</script>

{#snippet hints()}<FileHints {component} />{/snippet}

{#snippet list()}
    <FileList
        {component}
        {items}
        {editing}
        {pending}
        {layout}
        instructions={sortable ? instructions : undefined}
        {removable}
        {openerOf}
        onReorder={write}
        onRemove={remove}
        onDismiss={cancel}
    />
{/snippet}

{#snippet zone()}
    {#if !locked && room > 0}
        <FileDropZone
            {id}
            multiple={!!component.multiple}
            accept={accepted(component.acceptedFileTypes ?? [], !!component.image)}
            {room}
            replacing={!component.multiple && values.length > 0}
            row={layout === 'avatar'}
            invalid={!!error}
            {ariaDescribedBy}
            pastes={!component.withoutPasting}
            class={layout === 'avatar' ? 'min-w-0 flex-1' : undefined}
            onFiles={add}
            {onBlur}
            children={hinted ? hints : undefined}
        />
    {/if}
{/snippet}

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    {#if layout === 'avatar'}
        <div class="flex items-center gap-4">
            {#if listed}
                {@render list()}
            {:else}
                <span
                    aria-hidden="true"
                    class={cn(
                        'flex size-18 shrink-0 items-center justify-center rounded-full text-xl font-medium',
                        person ? avatarClass(person) : 'bg-muted text-muted-foreground',
                    )}
                >
                    {#if person}{initials(person)}{:else}<UserIcon class="size-6" />{/if}
                </span>
            {/if}
            {@render zone()}
        </div>
    {:else}
        {#if listed}{@render list()}{/if}
        {@render zone()}
    {/if}
    {#if editing[0]}
        {#key editing[0].key}
            <Suspense><ImageEditor file={editing[0].file} {component} onDone={edited} /></Suspense>
        {/key}
    {/if}
    <OpenedFile {viewer} />
    {#if sortable}<SortableInstructions id={instructions} />{/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
