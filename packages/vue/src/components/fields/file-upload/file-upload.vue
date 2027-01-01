<script lang="ts">
import type { FileUpload, FormStore, UploadTarget } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { lazyPart } from '@/lib/lazy';

// The image editor brings UI SDK's cropper, so it loads the first time a field opens it.
const ImageEditor = lazyPart(() => import('./image-editor.vue'));

let nextKey = 0;

const fileName = (path: string) => path.slice(path.lastIndexOf('/') + 1);
</script>

<script setup lang="ts">
import { avatarClass, initials, type FileDetails } from '@halogenhq/core';
import { canShow, type FileItemValue } from '@halogenhq/core/files';
import { filesOf, forgetUploaded, isWritableImage, uploadedFile, uploadToField } from '@halogenhq/core/image';
import {
    createUploadQueue,
    holdFileFocus,
    storedFileName,
    type PendingUpload,
    acceptedTypes,
} from '@halogenhq/core/upload';
import { UserIcon } from '@lucide/vue';
import type { ImageCrop } from '@ui-sdk/vue/image-cropper';
import { computed, nextTick, shallowRef, useId } from 'vue';
import type { ControlProps } from '@/components/fields/props';
import { SortableInstructions } from '@/components/fields/sortable';
import { useFileViewer } from '@/components/files/use-file-viewer';
import PartSuspense from '@/components/suspense.vue';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import FileDropZone from '@/components/fields/file-drop-zone.vue';
import FileHints from './file-hints.vue';
import FileList from './file-list.vue';
import type { Editing } from './files';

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
    store,
    uploads: pending = [],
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
        // The form that holds the field's uploads, and those of them on their way or failed.
        store?: FormStore;
        uploads?: readonly PendingUpload[];
    }
>();
const emit = defineEmits<{ change: [value: FormDataConvertible]; blur: [] }>();
const panel = usePanel();
const t = useTranslator();
const locale = useFormattingLocale();
const queue = createUploadQueue(component.maxParallelUploads ?? Infinity);
const editing = shallowRef<Editing[]>([]);
const values = computed(() => filesOf(value));

const locked = computed(() => disabled || !!component.readOnly || !target);
const removable = computed(() => !locked.value && !component.withoutDeleting);
const previews = computed(() => !!component.image && !component.withoutPreviews);
// A single file that the field holds is replaced by the next, which the zone takes while none is on its way.
const room = computed(() => {
    const coming = pending.filter((file) => !file.error).length + editing.value.length;
    return component.multiple ? (component.maxFiles ?? Infinity) - values.value.length - coming : 1 - coming;
});
const layout = computed(() => (component.avatar ? 'avatar' : (component.panelLayout ?? 'list')));
const sortable = computed(() => !locked.value && !!component.reorderable && !!component.multiple);
const instructions = useId();

const items = computed(() =>
    values.value.map((item): FileItemValue => {
        const known = uploadedFile(item);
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
    emit('change', (component.multiple ? next : (next[0] ?? null)) as FormDataConvertible);
}
async function keepFocus(change: () => void) {
    const giveBack = holdFileFocus(id);
    change();
    await nextTick();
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
        panelPath: panel.value.path,
        target,
        path: path ?? component.name,
        queue,
        locale: locale.value,
        t,
        draw: (change) => void keepFocus(change),
    });
}

function add(files: File[]) {
    for (const file of files) {
        if (component.imageEditor && component.image && isWritableImage(file)) {
            editing.value = [...editing.value, { key: nextKey++, file }];
        } else {
            upload(file);
        }
    }
}
function edited(crop: ImageCrop | null) {
    const [current, ...rest] = editing.value;
    void keepFocus(() => {
        editing.value = rest;
        if (current && crop) upload(current.file, crop);
    });
}
function remove(item: string) {
    forgetUploaded(item);
    void keepFocus(() => write(values.value.filter((candidate) => candidate !== item)));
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
const listed = computed(() => items.value.length > 0 || pending.length > 0 || editing.value.length > 0);
const zone = computed(() => ({
    id,
    label: component.label,
    multiple: !!component.multiple,
    accept: acceptedTypes(component.acceptedFileTypes ?? [], !!component.image),
    room: room.value,
    replacing: !component.multiple && values.value.length > 0,
    row: layout.value === 'avatar',
    invalid: !!error,
    ariaDescribedBy,
    pastes: !component.withoutPasting,
    class: layout.value === 'avatar' ? 'min-w-0 flex-1' : undefined,
    onBlur: () => emit('blur'),
    onFiles: (files: File[]) => void keepFocus(() => add(files)),
}));
const list = computed(() => ({
    component,
    items: items.value,
    editing: editing.value,
    pending,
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
</template>
