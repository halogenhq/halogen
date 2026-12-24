<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import { ArrowDownIcon, ArrowUpIcon, XIcon } from '@lucide/vue';
import { computed } from 'vue';
import { SortableHandle, SortableItem } from '@/components/fields/sortable';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import FileBox from './file-box.vue';
import FileItem from './file-item.vue';
import type { FileItemValue } from './files';

const { item, component, instructions } = defineProps<{
    item: FileItemValue;
    component: FileUpload;
    layout: string;
    open?: ReturnType<FileOpeners['opener']>;
    // The id of the sortable list's instructions, whose item the file then is.
    instructions?: string;
    removable: boolean;
    isFirst: boolean;
    isLast: boolean;
}>();
const emit = defineEmits<{ move: [by: number]; remove: [] }>();
const t = useTranslator();
const label = computed(() => ({ label: item.label }));
const moves = computed(() => !!instructions && component.reorderableWithButtons);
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
            <Button
                v-if="moves"
                type="button"
                variant="ghost"
                size="icon-sm"
                :disabled="isFirst"
                :aria-label="t('forms.fields.file_upload.move_up', label)"
                @click="emit('move', -1)"
            >
                <ArrowUpIcon aria-hidden="true" />
            </Button>
            <Button
                v-if="moves"
                type="button"
                variant="ghost"
                size="icon-sm"
                :disabled="isLast"
                :aria-label="t('forms.fields.file_upload.move_down', label)"
                @click="emit('move', 1)"
            >
                <ArrowDownIcon aria-hidden="true" />
            </Button>
            <Button
                v-if="removable"
                type="button"
                variant="ghost"
                size="icon-sm"
                :aria-label="t('forms.fields.file_upload.remove', label)"
                @click="emit('remove')"
            >
                <XIcon aria-hidden="true" />
            </Button>
        </FileItem>
    </component>
</template>
