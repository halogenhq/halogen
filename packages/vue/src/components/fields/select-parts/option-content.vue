<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import Icon from '@/components/icon.vue';

defineProps<{
    option: SelectOption;
    // Whether an option of the list has a picture, whose place the others keep empty.
    isPictured: boolean;
}>();
</script>

<template>
    <template v-if="!isPictured && !option.icon && !option.description">{{ option.label }}</template>
    <span v-else class="flex min-w-0 items-center gap-2">
        <img v-if="option.image" :src="option.image" alt="" class="size-6 shrink-0 rounded-full object-cover" />
        <span v-else-if="isPictured" class="size-6 shrink-0" />
        <Icon v-if="option.icon" :name="option.icon" aria-hidden="true" class="size-4 shrink-0" />
        <span class="flex min-w-0 flex-col">
            <span>{{ option.label }}</span>
            <span v-if="option.description" class="text-xs text-muted-foreground">{{ option.description }}</span>
        </span>
    </span>
</template>
