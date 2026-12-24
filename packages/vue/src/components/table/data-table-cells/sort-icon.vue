<script setup lang="ts">
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon } from '@lucide/vue';

defineProps<{ direction: false | 'asc' | 'desc' }>();
</script>

<template>
    <ArrowUpIcon v-if="direction === 'asc'" />
    <ArrowDownIcon v-else-if="direction === 'desc'" />
    <ArrowUpDownIcon
        v-else
        class="text-muted-foreground opacity-0 group-hover/button:opacity-100 group-focus-visible/button:opacity-100"
    />
</template>
