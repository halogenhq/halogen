<script lang="ts">
import { formatKilobytes, type FileUpload, type UploadTarget } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { lazyPart } from '@/lib/lazy';

// The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
const ImageEditor = lazyPart(() => import('./image-editor.vue'));

// By token, with the name of the file and an image's preview, of the file itself. They outlive the field, as a tab or a
// step that hides it unmounts it.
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

<script setup lang="ts">
import { avatarClass, errorId, initials, type FileDetails } from '@halogenhq/core';
import { canShow } from '@halogenhq/core/files';
import { isWritableImage, prepareImage } from '@halogenhq/core/image';
import { createUploadQueue, storedFileName, uploadError, uploadFile } from '@halogenhq/core/upload';
import { UserIcon } from '@lucide/vue';
import type { ImageCrop } from '@ui-sdk/vue/image-cropper';
import { computed, shallowRef, useId, watch } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlProps } from '@/components/fields/props';
import { SortableInstructions } from '@/components/fields/sortable';
import { useFileViewer } from '@/components/files/use-file-viewer';
import PartSuspense from '@/components/suspense.vue';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import FileDropZone, { accepted } from '@/components/fields/file-drop-zone.vue';
import FileHints from './file-hints.vue';
import FileList from './file-list.vue';
import type { Editing, FileItemValue, Pending } from './files';

// Each file uploads on its own to `{panel}/uploads` for `target`, and the field's value takes the token that it
// answers. An image goes through `prepareImage` first, after the image editor when the field has one. The form doesn't
// save while a file uploads.
const {
    component,
    value,
    id,
    ariaDescribedBy,
    error,
    disabled,
    target,
    path,
    urls,
    downloadUrls,
    details,
    names,
    trackUpload,
    onChange,
} = defineProps<
    ControlProps<FileUpload> & {
        // The uploads' tokens bind to it. Without it, the field uploads nothing.
        target?: UploadTarget;
        // The field's name, or in a repeater's items, as `speakers.photo`.
        path?: string;
        // The record's files, by path: the URLs that show them, those that download them and, of an openable field,
        // what the viewer shows of each.
        urls?: Record<string, string>;
        downloadUrls?: Record<string, string>;
        details?: Record<string, FileDetails>;
        // The value of the field that `fileNamesField` names: the names that the stored files had, by path.
        names?: unknown;
        // Whose picture it is, whose initials an empty avatar shows.
        person?: string;
        // The form doesn't save until the returned function ends the upload.
        trackUpload?: () => () => void;
        // A prop rather than an emit, which Vue drops once a hidden tab has unmounted the field that still uploads.
        onChange: (value: FormDataConvertible) => void;
    }
>();
const emit = defineEmits<{ blur: [] }>();
const panel = usePanel();
const t = useTranslator();
const locale = useFormattingLocale();
const queue = createUploadQueue(component.maxParallelUploads ?? Infinity);
const pending = shallowRef<Pending[]>([]);
const editing = shallowRef<Editing[]>([]);
const values = computed(() => toValues(value));
// The latest value, which an upload that ends after another writes on.
let latest = values.value;
watch(values, (next) => (latest = next), { flush: 'sync' });

const locked = computed(() => disabled || !!component.readOnly || !target);
const removable = computed(() => !locked.value && !component.withoutDeleting);
const previews = computed(() => !!component.image && !component.withoutPreviews);
// A single file that the field holds is replaced by the next, which the zone takes while none is on its way.
const room = computed(() => {
    const coming = pending.value.filter((file) => !file.error).length + editing.value.length;
    return component.multiple ? (component.maxFiles ?? Infinity) - values.value.length - coming : 1 - coming;
});
const layout = computed(() => (component.avatar ? 'avatar' : (component.panelLayout ?? 'list')));
const sortable = computed(() => !locked.value && !!component.reorderable && !!component.multiple);
const instructions = useId();

const items = computed(() =>
    values.value.map((item): FileItemValue => {
        const known = uploaded.get(item);
        return {
            value: item,
            label: known?.name ?? storedFileName(names, item) ?? fileName(item),
            preview: previews.value ? (known?.preview ?? urls?.[item]) : undefined,
            downloadUrl: downloadUrls?.[item],
            file: details?.[item],
        };
    }),
);
const shown = computed(() => items.value.flatMap(({ file }) => (file && canShow(file) ? [file] : [])));
const { opener, viewer: Viewer } = useFileViewer(shown);
const openerOf = ({ file }: FileItemValue) => (file && canShow(file) ? opener(shown.value.indexOf(file)) : undefined);

function write(next: string[]) {
    latest = next;
    onChange((component.multiple ? next : (next[0] ?? null)) as FormDataConvertible);
}
function update(key: number, change: Partial<Pending>) {
    pending.value = pending.value.map((file) => (file.key === key ? { ...file, ...change } : file));
}
function dismiss(key: number) {
    pending.value = pending.value.filter((file) => file.key !== key);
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
    const kept = component.multiple ? pending.value : pending.value.filter((other) => !other.error);
    pending.value = [...kept, { key, name: file.name, progress: 0, controller }];
    const end = trackUpload?.();
    try {
        const prepared = await prepareImage(file, component, crop);
        const problem = sizeProblem(prepared, component);
        if (problem) {
            update(key, { error: t(problem.message, { size: formatKilobytes(problem.size, locale.value) }) });
            return;
        }
        const token = await queue(() =>
            uploadFile({
                panelPath: panel.value.path,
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
            editing.value = [...editing.value, { key: nextKey++, file }];
        } else {
            void upload(file);
        }
    }
}
function edited(crop: ImageCrop | null) {
    const [current, ...rest] = editing.value;
    editing.value = rest;
    if (current && crop) void upload(current.file, crop);
}
function remove(item: string) {
    const preview = uploaded.get(item)?.preview;
    if (preview) URL.revokeObjectURL(preview);
    uploaded.delete(item);
    write(values.value.filter((candidate) => candidate !== item));
}

const hinted = computed(() => {
    const { maxSize, multiple, maxFiles, imageAspectRatio, imageDimensions: bounds } = component;
    return (
        maxSize != null ||
        (multiple && maxFiles != null) ||
        !!imageAspectRatio ||
        [bounds?.minWidth, bounds?.maxWidth, bounds?.minHeight, bounds?.maxHeight].some((bound) => bound != null)
    );
});
const listed = computed(() => items.value.length > 0 || pending.value.length > 0 || editing.value.length > 0);
const zone = computed(() => ({
    id,
    multiple: !!component.multiple,
    accept: accepted(component.acceptedFileTypes ?? [], !!component.image),
    room: room.value,
    replacing: !component.multiple && values.value.length > 0,
    row: layout.value === 'avatar',
    invalid: !!error,
    ariaDescribedBy,
    pastes: !component.withoutPasting,
    class: layout.value === 'avatar' ? 'min-w-0 flex-1' : undefined,
    onBlur: () => emit('blur'),
    onFiles: add,
}));
const list = computed(() => ({
    component,
    items: items.value,
    editing: editing.value,
    pending: pending.value,
    layout: layout.value,
    instructions: sortable.value ? instructions : undefined,
    removable: removable.value,
    openerOf,
    onReorder: write,
    onRemove: remove,
    onDismiss: cancel,
}));
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <div v-if="layout === 'avatar'" class="flex items-center gap-4">
            <FileList v-if="listed" v-bind="list" />
            <span
                v-else
                aria-hidden="true"
                :class="
                    cn(
                        'flex size-18 shrink-0 items-center justify-center rounded-full text-xl font-medium',
                        person ? avatarClass(person) : 'bg-muted text-muted-foreground',
                    )
                "
            >
                <template v-if="person">{{ initials(person) }}</template>
                <UserIcon v-else class="size-6" />
            </span>
            <FileDropZone v-if="!locked && room > 0" v-bind="zone">
                <template v-if="hinted" #default><FileHints :component="component" /></template>
            </FileDropZone>
        </div>
        <template v-else>
            <FileList v-if="listed" v-bind="list" />
            <FileDropZone v-if="!locked && room > 0" v-bind="zone">
                <template v-if="hinted" #default><FileHints :component="component" /></template>
            </FileDropZone>
        </template>
        <PartSuspense v-if="editing[0]">
            <ImageEditor :key="editing[0].key" :file="editing[0].file" :component="component" @done="edited" />
        </PartSuspense>
        <Viewer />
        <SortableInstructions v-if="sortable" :id="instructions" />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
