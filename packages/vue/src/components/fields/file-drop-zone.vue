<script lang="ts">
// MIME types, and extensions with their dot.
export function accepted(types: string[], image: boolean) {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}

// File Input holds no file of its own: the field keeps tokens, so each accepted file goes to `files` at once.
const NO_FILES: File[] = [];
</script>

<script setup lang="ts">
import { UploadIcon } from '@lucide/vue';
import {
    FileInput,
    FileInputDropzone,
    type FileInputValueChangeDetails,
    type FileRejection,
} from '@ui-sdk/vue/file-input';
import { computed, shallowRef, type HTMLAttributes } from 'vue';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia } from '@/components/ui/empty';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import FileTrigger from './file-trigger.vue';

// File Input checks the files' types and count, and announces what it took. It uploads nothing itself, so any field
// that takes files can use the zone. The slot shows below the call to drop, such as the largest size.
const {
    id,
    label,
    replacing,
    invalid,
    ariaDescribedBy,
    pastes = true,
    class: className,
} = defineProps<{
    // The browse button's, which the field's label names, so a press on the label opens the picker.
    id: string;
    // The field's, which the button's name starts with before the word that it shows.
    label: string;
    multiple: boolean;
    // The types that the field takes (see `accepted`).
    accept?: string;
    // How many more files the field takes: File Input takes the first ones and refuses the rest.
    room: number;
    // A smaller zone says so with its own button.
    replacing?: boolean;
    // Draws the zone as one low row, beside an avatar.
    row?: boolean;
    invalid?: boolean;
    ariaDescribedBy?: string;
    // A file pasted while the focus is in the zone counts as dropped.
    pastes?: boolean;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{
    // The files that File Input accepted.
    files: [files: File[]];
    blur: [];
}>();
const t = useTranslator();
const refused = shallowRef<FileRejection[]>([]);
const trigger = computed(() => ({ id, label, replacing, invalid, ariaDescribedBy }));

function take(_: File[], details: FileInputValueChangeDetails) {
    if (details.reason === 'paste' && !pastes) return;
    refused.value = [];
    emit('files', details.added);
}
</script>

<template>
    <FileInput
        :value="NO_FILES"
        :multiple="multiple"
        :accept="accept"
        :max-files="room"
        :announcement="
            ({ added }) => (added.length > 0 ? t('forms.fields.file_upload.added', { count: added.length }) : null)
        "
        :class="cn('flex flex-col gap-1', className)"
        @value-change="take"
        @reject="(next) => (refused = next)"
    >
        <FileInputDropzone
            :class="
                cn(
                    'gap-2 border border-input data-dragging:bg-muted data-drag-reject:border-destructive',
                    replacing && 'flex-row flex-wrap justify-start p-2 text-start',
                    row && 'min-h-18 flex-row flex-wrap justify-center gap-x-3 gap-y-1 px-3 py-2',
                    invalid && 'border-destructive',
                )
            "
        >
            <template #render="{ props, children }">
                <Empty v-bind="props"><component :is="children" /></Empty>
            </template>
            <template v-if="replacing">
                <FileTrigger v-bind="trigger" @blur="emit('blur')" />
                <EmptyDescription>{{ t('forms.fields.file_upload.drop_replace') }}</EmptyDescription>
                <EmptyDescription v-if="$slots.default"><slot /></EmptyDescription>
            </template>
            <template v-else-if="row">
                <EmptyDescription class="flex items-center gap-2">
                    <UploadIcon aria-hidden="true" class="size-4 shrink-0" />
                    <span>
                        {{ t('forms.fields.file_upload.drop') }}
                        <FileTrigger v-bind="trigger" @blur="emit('blur')" />
                    </span>
                </EmptyDescription>
                <EmptyDescription v-if="$slots.default"><slot /></EmptyDescription>
            </template>
            <EmptyHeader v-else>
                <EmptyMedia variant="icon"><UploadIcon aria-hidden="true" /></EmptyMedia>
                <EmptyDescription>
                    {{ t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop') }}
                    <FileTrigger v-bind="trigger" @blur="emit('blur')" />
                </EmptyDescription>
                <EmptyDescription v-if="$slots.default"><slot /></EmptyDescription>
            </EmptyHeader>
        </FileInputDropzone>
        <ul v-if="refused.length > 0" role="alert" class="flex flex-col gap-0.5 text-sm text-destructive">
            <li v-for="{ file, reasons } in refused" :key="`${file.name}:${file.size}:${file.lastModified}`">
                {{
                    t(
                        reasons.includes('file-type')
                            ? 'forms.fields.file_upload.wrong_type'
                            : 'forms.fields.file_upload.too_many',
                        { label: file.name },
                    )
                }}
            </li>
        </ul>
    </FileInput>
</template>
