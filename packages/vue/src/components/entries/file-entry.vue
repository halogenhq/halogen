<script setup lang="ts">
import type { FileEntry } from '@halogenhq/core';
import { canShow, isFileDetails } from '@halogenhq/core/files';
import { computed } from 'vue';
import { Placeholder } from '@/components/columns/placeholder';
import FileRow from '@/components/entries/file-row.vue';
import { useFileViewer } from '@/components/files/use-file-viewer';

const { component, value } = defineProps<{ component: FileEntry; value: unknown }>();

const files = computed(() => (Array.isArray(value) ? value : []).filter(isFileDetails));
const shown = computed(() => files.value.filter(canShow));
const { opener, viewer: Viewer } = useFileViewer(shown);
</script>

<template>
    <span v-if="!files.length" class="text-sm"><Placeholder :text="component.placeholder" /></span>
    <template v-else>
        <ul class="flex w-full max-w-xl min-w-0 flex-col gap-2">
            <FileRow
                v-for="(file, index) in files"
                :key="index"
                :file="file"
                :open="canShow(file) ? opener(shown.indexOf(file)) : undefined"
            />
        </ul>
        <Viewer />
    </template>
</template>
