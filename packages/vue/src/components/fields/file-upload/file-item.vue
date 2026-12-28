<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import type { FileItemValue } from '@halogenhq/core/files';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { ItemActions, ItemContent, ItemHeader, ItemMedia, ItemTitle } from '@/components/ui/item';
import FileLinks from './file-links.vue';
import FileThumbnail from './file-thumbnail.vue';

// What a `FileBox` holds of a file. The slots are the list's handle, the buttons that move the file and its others.
defineProps<{
    item: FileItemValue;
    layout: string;
    component: FileUpload;
    open?: ReturnType<FileOpeners['opener']>;
}>();
</script>

<template>
    <!-- A portrait's buttons sit on its corner, as a profile picture's editor puts them, rather than under it. Their
    tray is opaque over the picture, on the surface the field shows. -->
    <template v-if="layout === 'avatar'">
        <FileThumbnail :preview="item.preview" class="size-18 rounded-full" />
        <span class="sr-only">{{ item.label }}</span>
        <div
            class="absolute -end-1 -bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs empty:hidden in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover"
        >
            <slot name="handle" />
            <FileLinks :item="item" :component="component" :open="open" />
            <slot />
        </div>
    </template>
    <template v-else-if="layout === 'grid'">
        <ItemHeader class="relative">
            <FileThumbnail :preview="item.preview" class="aspect-square size-auto w-full" />
            <!-- The card's line has no room for them. -->
            <div
                v-if="$slots.moves"
                class="absolute end-1 bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover"
            >
                <slot name="moves" />
            </div>
        </ItemHeader>
        <slot name="handle" />
        <ItemContent class="min-w-20">
            <ItemTitle class="max-w-full"><span class="truncate">{{ item.label }}</span></ItemTitle>
        </ItemContent>
        <ItemActions class="ms-auto gap-1 empty:hidden">
            <FileLinks :item="item" :component="component" :open="open" />
            <slot />
        </ItemActions>
    </template>
    <template v-else>
        <slot name="handle" />
        <ItemMedia variant="image"><FileThumbnail :preview="item.preview" /></ItemMedia>
        <!-- The buttons go under a name that they would leave too little room. -->
        <ItemContent :class="$slots.moves ? 'min-w-24' : 'min-w-40'">
            <ItemTitle class="max-w-full"><span class="truncate">{{ item.label }}</span></ItemTitle>
        </ItemContent>
        <ItemActions class="ms-auto empty:hidden">
            <FileLinks :item="item" :component="component" :open="open" />
            <slot name="moves" />
            <slot />
        </ItemActions>
    </template>
</template>
