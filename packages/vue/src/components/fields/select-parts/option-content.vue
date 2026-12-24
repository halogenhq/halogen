<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import Icon from '@/components/icon.vue';

defineProps<{ option: SelectOption }>();
</script>

<template>
    <template v-if="!option.image && !option.icon && !option.description">{{ option.label }}</template>
    <span v-else class="flex min-w-0 items-center gap-2">
        <img v-if="option.image" :src="option.image" alt="" class="size-6 shrink-0 rounded-full object-cover" />
        <Icon v-if="option.icon" :name="option.icon" aria-hidden="true" class="size-4 shrink-0" />
        <span class="flex min-w-0 flex-col">
            <span>{{ option.label }}</span>
            <span v-if="option.description" class="text-xs text-muted-foreground">{{ option.description }}</span>
        </span>
    </span>
</template>
