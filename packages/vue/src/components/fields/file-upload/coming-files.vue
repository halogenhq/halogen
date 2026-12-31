<script setup lang="ts">
import type { PendingUpload } from '@halogenhq/core/upload';
import { XIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { useTranslator } from '@/lib/i18n';
import type { Editing } from './files';
import PendingItem from './pending-item.vue';

// The images that wait for the editor, then the uploads.
defineProps<{ editing: Editing[]; pending: readonly PendingUpload[]; layout: string }>();
const emit = defineEmits<{ dismiss: [file: PendingUpload] }>();
const t = useTranslator();
</script>

<template>
    <PendingItem v-for="{ key, file } in editing" :key="key" :name="file.name" :layout="layout">
        <span role="status" class="text-sm text-muted-foreground">
            {{ t('forms.fields.file_upload.editing', { label: file.name }) }}
        </span>
    </PendingItem>
    <PendingItem v-for="file in pending" :key="file.key" :name="file.name" :layout="layout">
        <span v-if="file.error" role="alert" class="text-sm text-destructive">{{ file.error }}</span>
        <ProgressBar
            v-else
            :value="file.progress"
            :label="t('forms.fields.file_upload.uploading', { label: file.name })"
        />
        <template #action>
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                data-file-remove=""
                :aria-label="t('forms.fields.file_upload.remove', { label: file.name })"
                @click="emit('dismiss', file)"
            >
                <XIcon aria-hidden="true" />
            </Button>
        </template>
    </PendingItem>
</template>
