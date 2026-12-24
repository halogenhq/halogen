<script setup lang="ts">
import { colorClass, type Action } from '@halogenhq/core';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { cn } from '@/lib/cn';

// Inline in the heading's first line, so it travels with the text whether the header centres it or not.
const { action } = defineProps<{ action: Action }>();
const color = computed(() => action.modalIconColor ?? action.color);
</script>

<template>
    <Icon
        v-if="action.modalIcon"
        :name="action.modalIcon"
        aria-hidden="true"
        :class="cn('me-2 inline size-5 align-text-bottom', color ? colorClass(color, 'text') : 'text-muted-foreground')"
    />
</template>
