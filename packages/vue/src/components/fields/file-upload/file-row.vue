<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import type { FileItemValue } from '@halogenhq/core/files';
import { XIcon } from '@lucide/vue';
import { computed } from 'vue';
import { SortableButtons, SortableHandle, SortableItem } from '@/components/fields/sortable';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import FileBox from './file-box.vue';
import FileItem from './file-item.vue';

const { item, component, instructions } = defineProps<{
    item: FileItemValue;
    component: FileUpload;
    layout: string;
    open?: ReturnType<FileOpeners['opener']>;
    // The id of the sortable list's instructions, whose item the file then is.
    instructions?: string;
    removable: boolean;
}>();
const emit = defineEmits<{ remove: [] }>();
const t = useTranslator();
const moves = computed(() => !!instructions && !component.withoutReorderingButtons);
</script>

<template>
    <component :is="instructions ? SortableItem : FileBox" :value="item.value" :layout="layout">
        <template v-if="instructions" #render="{ props, children }">
            <FileBox v-bind="props" :layout="layout"><component :is="children" /></FileBox>
        </template>
        <FileItem :item="item" :layout="layout" :component="component" :open="open">
            <template v-if="instructions" #handle>
                <SortableHandle :value="item.value" :label="item.label" :instructions="instructions" />
            </template>
            <template v-if="moves" #moves>
                <SortableButtons :value="item.value" :label="item.label" :inline="layout === 'grid'" />
            </template>
            <Button
                v-if="removable"
                type="button"
                variant="ghost"
                size="icon-sm"
                data-file-remove=""
                :aria-label="t('forms.fields.file_upload.remove', { label: item.label })"
                @click="emit('remove')"
            >
                <XIcon aria-hidden="true" />
            </Button>
        </FileItem>
    </component>
</template>
