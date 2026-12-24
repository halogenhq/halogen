<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import { computed } from 'vue';
import { SortableList } from '@/components/fields/sortable';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { cn } from '@/lib/cn';
import ComingFiles from './coming-files.vue';
import FileRow from './file-row.vue';
import type { Editing, FileItemValue, Pending } from './files';

const { items, layout } = defineProps<{
    component: FileUpload;
    items: FileItemValue[];
    editing: Editing[];
    pending: Pending[];
    layout: string;
    // The id of the list's instructions, while its files may move.
    instructions?: string;
    removable: boolean;
    openerOf: (item: FileItemValue) => ReturnType<FileOpeners['opener']> | undefined;
}>();
const emit = defineEmits<{ reorder: [values: string[]]; remove: [value: string]; dismiss: [file: Pending] }>();
const values = computed(() => items.map(({ value }) => value));
const ordered = (order: string[]) => order.flatMap((value) => items.find((item) => item.value === value) ?? []);
const isFirst = (item: FileItemValue) => items[0] === item;
const isLast = (item: FileItemValue) => items.at(-1) === item;

// The files hold no error of the field's, whose colour they would take.
const classes = computed(() =>
    cn(
        'text-foreground',
        layout === 'grid' ? 'grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4' : 'flex flex-col gap-2',
    ),
);

function move(value: string, by: number) {
    const next = [...values.value];
    const from = next.indexOf(value);
    next.splice(from + by, 0, ...next.splice(from, 1));
    emit('reorder', next);
}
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
                :is-first="isFirst(item)"
                :is-last="isLast(item)"
                @move="(by) => move(item.value, by)"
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
            :is-first="isFirst(item)"
            :is-last="isLast(item)"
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
