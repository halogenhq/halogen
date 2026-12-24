<script setup lang="ts">
import type { UnorderedList } from '@halogenhq/core';

defineProps<{ component: UnorderedList }>();
</script>

<template>
    <ul class="list-disc ps-5 text-sm marker:text-muted-foreground">
        <li v-for="(item, index) in component.items" :key="index">{{ item }}</li>
    </ul>
</template>
