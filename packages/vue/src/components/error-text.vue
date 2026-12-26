<script setup lang="ts">
import type { ErrorPart } from '@halogenhq/core/error-page';

defineProps<{ parts: ErrorPart[] }>();
</script>

<template>
    <template v-for="{ text, isCode } in parts" :key="text">
        <code v-if="isCode" class="font-mono wrap-anywhere">{{ text }}</code>
        <template v-else>{{ text }}</template>
    </template>
</template>
