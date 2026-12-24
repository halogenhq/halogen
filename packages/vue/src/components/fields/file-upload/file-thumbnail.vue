<script setup lang="ts">
import { FileIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { preview, class: className } = defineProps<{ preview?: string; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <img v-if="preview" :src="preview" alt="" :class="cn('size-10 shrink-0 rounded object-cover', className)" />
    <span v-else :class="cn('flex size-10 shrink-0 items-center justify-center rounded bg-muted', className)">
        <FileIcon aria-hidden="true" class="size-4 text-muted-foreground" />
    </span>
</template>
