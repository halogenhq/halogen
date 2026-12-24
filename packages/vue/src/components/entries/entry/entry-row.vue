<script setup lang="ts">
// The value alone, or with what stands beside it in the `beside` slot.
const { beside } = defineProps<{ beside: boolean }>();
</script>

<template>
    <div v-if="beside" class="flex min-w-0 items-start gap-1">
        <div class="min-w-0"><slot /></div>
        <slot name="beside" />
    </div>
    <slot v-else />
</template>
