<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import type { FileItemValue } from '@halogenhq/core/files';
import { DownloadIcon, EyeIcon } from '@lucide/vue';
import { computed } from 'vue';
import DownloadLink from '@/components/files/download-link.vue';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

const { item, component, open } = defineProps<{
    item: FileItemValue;
    component: FileUpload;
    // For a file that the viewer shows.
    open?: ReturnType<FileOpeners['opener']>;
}>();
const t = useTranslator();
const stored = computed(() => (component.downloadable ? item.downloadUrl : undefined));
// An openable file that no viewer shows downloads.
const opened = computed(() =>
    !stored.value && component.openable && !open && item.file?.downloadUrl ? item.file : undefined,
);
</script>

<template>
    <Button
        v-if="stored || opened"
        variant="ghost"
        size="icon-sm"
        :aria-label="t('forms.fields.file_upload.download', { label: item.label })"
    >
        <template #render="{ props, children }">
            <DownloadLink v-if="opened" v-bind="props" :file="opened"><component :is="children" /></DownloadLink>
            <a v-else v-bind="props" :href="stored" :download="item.label"><component :is="children" /></a>
        </template>
        <DownloadIcon aria-hidden="true" />
    </Button>
    <Button
        v-if="open"
        type="button"
        variant="ghost"
        size="icon-sm"
        :aria-label="t('forms.fields.file_upload.open', { label: item.label })"
        v-bind="open"
    >
        <EyeIcon aria-hidden="true" />
    </Button>
</template>
