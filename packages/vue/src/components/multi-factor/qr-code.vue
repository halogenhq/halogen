<script setup lang="ts">
import { qrCode } from '@halogenhq/core/multi-factor-authentication';
import { computed } from 'vue';

// On a light ground that every camera reads.
const { text, label } = defineProps<{ text: string; label: string }>();
const code = computed(() => qrCode(text));
</script>

<template>
    <svg
        role="img"
        :aria-label="label"
        :viewBox="`0 0 ${code.size} ${code.size}`"
        shape-rendering="crispEdges"
        class="size-48 rounded-md bg-white text-black"
    >
        <path :d="code.path" fill="currentColor" />
    </svg>
</template>
