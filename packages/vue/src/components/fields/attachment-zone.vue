<script lang="ts">
// File Input holds no file of its own: each goes to the upload as it comes.
const NO_FILES: File[] = [];
</script>

<script setup lang="ts">
import {
    FileInput,
    FileInputDropzone,
    type FileInputController,
    type FileInputValueChangeDetails,
} from '@ui-sdk/vue/file-input';

// The editor in it attaches the files that the user picks, pastes into its text or drops on it. File Input leaves a
// paste of text alone, even with a picture beside it, as a spreadsheet copies its cells.
const { id } = defineProps<{
    // The editor's text, which takes what the user pastes into it.
    id: string;
    // The types that the field takes, by default any image.
    types?: string[];
    // An editor that attaches nothing still stops a dropped file, which the browser would open in place of the form.
    disabled: boolean;
    // Opens the picker.
    controller: FileInputController;
}>();
const emit = defineEmits<{
    files: [files: File[], dropped?: DragEvent];
    // With a file of another type, or without one as the user adds files that the field takes.
    refuse: [file?: File];
}>();

const text = () => document.getElementById(id);

function take(_: File[], details: FileInputValueChangeDetails) {
    if (details.rejected.length === 0) emit('refuse');
    emit('files', details.added, details.reason === 'drop' ? details.event : undefined);
}
</script>

<template>
    <FileInput
        :controller="controller"
        :value="NO_FILES"
        multiple
        :disabled="disabled"
        :accept="types?.join(',') || 'image/*'"
        :announcement="() => null"
        class="relative"
        @value-change="take"
        @reject="(rejected) => emit('refuse', rejected[0]?.file)"
    >
        <FileInputDropzone :paste-target="text" class="group/attachments"><slot /></FileInputDropzone>
    </FileInput>
</template>
