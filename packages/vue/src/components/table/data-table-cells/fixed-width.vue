<script setup lang="ts">
// A cell grows to fit its content, so the content of a column of a fixed width, which includes the cell's padding, is cut
// at that width.
defineProps<{ width: number | undefined }>();
</script>

<template>
    <div
        v-if="width !== undefined"
        class="truncate"
        :style="{ maxWidth: `calc(${width}px - 2 * var(--cell-padding))` }"
    >
        <slot />
    </div>
    <slot v-else />
</template>
