<script setup lang="ts">
import { colorClass, type FieldSlot } from '@halogenhq/core';
import Icon from '@/components/icon.vue';
import { cn } from '@/lib/cn';
import NoteHtml from './note-html.vue';

defineProps<{ content: Exclude<FieldSlot, { type: 'characterCount' }> }>();
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex items-center gap-1 text-sm',
                content.color ? colorClass(content.color, 'text') : 'text-muted-foreground',
            )
        "
    >
        <Icon v-if="content.icon" :name="content.icon" aria-hidden="true" class="size-3.5" />
        <NoteHtml v-if="content.html" :html="content.html" />
        <template v-else>{{ content.text }}</template>
    </span>
</template>
