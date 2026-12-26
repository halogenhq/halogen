<script setup lang="ts">
import { Item, ItemContent, ItemTitle } from '@/components/ui/item';
import CopyButton from './copy-button.vue';

// Its text is a command or a file to copy.
const { title, text } = defineProps<{ title: string; text: string }>();
</script>

<template>
    <Item class="flex-nowrap rounded-none border-0 border-t border-border py-3 ps-4 pe-7">
        <ItemContent class="min-w-0">
            <ItemTitle>{{ title }}</ItemTitle>
            <slot />
            <code class="font-mono text-xs wrap-anywhere text-muted-foreground">{{ text }}</code>
        </ItemContent>
        <CopyButton :text="text" />
    </Item>
</template>
