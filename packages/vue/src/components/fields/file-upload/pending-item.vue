<script setup lang="ts">
import { Item, ItemActions, ItemContent, ItemHeader, ItemMedia, ItemTitle } from '@/components/ui/item';
import { cn } from '@/lib/cn';
import FileThumbnail from './file-thumbnail.vue';

// A file that waits for the image editor, uploads or failed to.
defineProps<{ name: string; layout: string }>();
</script>

<template>
    <Item variant="outline" :size="layout === 'grid' ? 'xs' : 'sm'">
        <template #render="{ props }">
            <li v-bind="props">
                <ItemHeader v-if="layout === 'grid'">
                    <FileThumbnail class="aspect-square size-auto w-full" />
                </ItemHeader>
                <ItemMedia v-else variant="image" :class="cn(layout === 'avatar' && 'size-18! rounded-full')">
                    <FileThumbnail class="size-full" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full"><span class="truncate">{{ name }}</span></ItemTitle>
                    <slot />
                </ItemContent>
                <ItemActions v-if="$slots.action"><slot name="action" /></ItemActions>
            </li>
        </template>
    </Item>
</template>
