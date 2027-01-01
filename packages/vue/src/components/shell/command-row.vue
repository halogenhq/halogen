<script setup lang="ts">
import { isBrowserClick } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { CommandItem } from '@/components/ui/command';
import { cn } from '@/lib/cn';

// `href` is where the command leads, which makes it a link that the browser can open in a tab.
const { class: className, href } = defineProps<{ class?: HTMLAttributes['class']; href?: string }>();
const emit = defineEmits<{ select: [] }>();

// The registry keeps the room of its check on every row, which would hold the details off the row's end.
const classes =
    'min-h-9 gap-3 px-3 pointer-coarse:min-h-11 not-data-[checked=true]:[&>svg:last-child]:hidden [&>svg:first-child]:text-muted-foreground';

function select(event: Event) {
    if (href !== undefined && isBrowserClick(event)) return;
    event.preventDefault();
    emit('select');
}
</script>

<template>
    <CommandItem :class="cn(classes, className)" @select="select">
        <template v-if="href !== undefined" #render="{ props, children }">
            <a v-bind="props" :href="href" tabindex="-1"><component :is="children" /></a>
        </template>
        <slot />
    </CommandItem>
</template>
