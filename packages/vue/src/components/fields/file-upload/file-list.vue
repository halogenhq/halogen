<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import type { FileItemValue } from '@halogenhq/core/files';
import type { PendingUpload } from '@halogenhq/core/upload';
import { computed } from 'vue';
import { SortableList } from '@/components/fields/sortable';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { cn } from '@/lib/cn';
import ComingFiles from './coming-files.vue';
import FileRow from './file-row.vue';
import type { Editing } from './files';

const { items, layout } = defineProps<{
    component: FileUpload;
    items: FileItemValue[];
    editing: Editing[];
    pending: readonly PendingUpload[];
    layout: string;
    // The id of the list's instructions, while its files may move.
    instructions?: string;
    removable: boolean;
    openerOf: (item: FileItemValue) => ReturnType<FileOpeners['opener']> | undefined;
}>();
const emit = defineEmits<{ reorder: [values: string[]]; remove: [value: string]; dismiss: [file: PendingUpload] }>();
const values = computed(() => items.map(({ value }) => value));
const ordered = (order: string[]) => order.flatMap((value) => items.find((item) => item.value === value) ?? []);

// The files hold no error of the field's, whose colour they would take.
const classes = computed(() =>
    cn(
        'text-foreground',
        layout === 'grid' ? 'grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4' : 'flex flex-col gap-2',
    ),
);
</script>

<template>
    <SortableList
        v-if="instructions"
        :keys="values"
        :orientation="layout === 'grid' ? 'grid' : 'vertical'"
        @reorder="(next) => emit('reorder', next)"
    >
        <template #render="{ props, children }">
            <ul v-bind="props" :class="classes">
                <component :is="children" />
            </ul>
        </template>
        <template #default="{ order }">
            <FileRow
                v-for="item in ordered(order)"
                :key="item.value"
                :item="item"
                :component="component"
                :layout="layout"
                :open="openerOf(item)"
                :instructions="instructions"
                :removable="removable"
                @remove="emit('remove', item.value)"
            />
            <ComingFiles
                :editing="editing"
                :pending="pending"
                :layout="layout"
                @dismiss="(file) => emit('dismiss', file)"
            />
        </template>
    </SortableList>
    <ul v-else :class="classes">
        <FileRow
            v-for="item in items"
            :key="item.value"
            :item="item"
            :component="component"
            :layout="layout"
            :open="openerOf(item)"
            :removable="removable"
            @remove="emit('remove', item.value)"
        />
        <ComingFiles
            :editing="editing"
            :pending="pending"
            :layout="layout"
            @dismiss="(file) => emit('dismiss', file)"
        />
    </ul>
</template>
