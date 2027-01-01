<script setup lang="ts">
// A caption breaks at its picture's width, which a small picture's would leave without room.
const { caption } = defineProps<{ caption?: string }>();
</script>

<template>
    <span v-if="caption" class="inline-flex min-w-32 shrink-0 flex-col items-start gap-1">
        <slot />
        <span class="w-0 min-w-full text-xs break-words whitespace-pre-line text-muted-foreground">{{ caption }}</span>
    </span>
    <slot v-else />
</template>
