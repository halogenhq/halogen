<script module lang="ts">
    import type { FileUpload, FormStore, UploadTarget } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { lazyPart } from '@/lib/lazy';

    // The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
    const ImageEditor = lazyPart(() => import('./image-editor.svelte'), 'ImageEditor');

    let nextKey = 0;

    const fileName = (path: string) => path.slice(path.lastIndexOf('/') + 1);
</script>

<script lang="ts">
    import { avatarClass, initials, type FieldProps, type FileDetails } from '@halogenhq/core';
    import { canShow, type FileItemValue } from '@halogenhq/core/files';
    import { filesOf, forgetUploaded, isWritableImage, uploadedFile, uploadToField } from '@halogenhq/core/image';
    import {
        createUploadQueue,
        holdFileFocus,
        storedFileName,
        type PendingUpload,
        acceptedTypes,
    } from '@halogenhq/core/upload';
    import UserIcon from '@lucide/svelte/icons/user';
    import type { ImageCrop } from '@ui-sdk/svelte/image-cropper';
    import { tick, untrack } from 'svelte';
    import FileDropZone from '@/components/fields/file-drop-zone.svelte';
    import { SortableInstructions } from '@/components/fields/sortable';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import FileHints from './file-hints.svelte';
    import FileList from './file-list.svelte';
    import type { Editing } from './files';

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
        store,
        uploads: pending = [],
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
        // The form that holds the field's uploads, and those of them on their way or failed.
        store?: FormStore;
        uploads?: readonly PendingUpload[];
    } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const queue = untrack(() => createUploadQueue(component.maxParallelUploads ?? Infinity));
    const instructions = $props.id();
    let editing = $state.raw<Editing[]>([]);
    const values = $derived(filesOf(value));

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
            const known = uploadedFile(item);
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
        onChange((component.multiple ? next : (next[0] ?? null)) as FormDataConvertible);
    }
    async function keepFocus(change: () => void) {
        const giveBack = holdFileFocus(id);
        change();
        await tick();
        giveBack();
    }
    function cancel(file: PendingUpload) {
        void keepFocus(() => store?.dropUpload(file.key));
    }

    function upload(file: File, crop?: ImageCrop) {
        if (!target || !store) return;
        void uploadToField({
            store,
            component,
            file,
            crop,
            panelPath: panel.current.path,
            target,
            path: path ?? component.name,
            queue,
            locale: locale.current,
            t,
            draw: (change) => void keepFocus(change),
        });
    }

    function add(files: File[]) {
        for (const file of files) {
            if (component.imageEditor && component.image && isWritableImage(file)) {
                editing = [...editing, { key: nextKey++, file }];
            } else {
                upload(file);
            }
        }
    }
    function edited(crop: ImageCrop | null) {
        const [current, ...rest] = editing;
        void keepFocus(() => {
            editing = rest;
            if (current && crop) upload(current.file, crop);
        });
    }
    function remove(item: string) {
        forgetUploaded(item);
        void keepFocus(() => write(values.filter((candidate) => candidate !== item)));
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
            label={component.label}
            multiple={!!component.multiple}
            accept={acceptedTypes(component.acceptedFileTypes ?? [], !!component.image)}
            {room}
            replacing={!component.multiple && values.length > 0}
            row={layout === 'avatar'}
            invalid={!!error}
            {ariaDescribedBy}
            pastes={!component.withoutPasting}
            class={layout === 'avatar' ? 'min-w-0 flex-1' : undefined}
            onFiles={(files) => void keepFocus(() => add(files))}
            {onBlur}
            children={hinted ? hints : undefined}
        />
    {/if}
{/snippet}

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
