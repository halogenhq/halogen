<script setup lang="ts">
import type { Flex } from '@halogenhq/core';
import { flexRow } from '@halogenhq/core/form-layout';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

// A row once its own container is as wide as its `from` size, or always without one, so that a main column and an aside
// sit side by side only where the region holds both.
const { component, class: className } = defineProps<{ component: Flex; class?: HTMLAttributes['class'] }>();
const classes = 'flex flex-col gap-5 max-sm:has-data-halogen-card:gap-3';
</script>

<template>
    <div data-slot="flex-container" class="@container">
        <div data-slot="flex" v-bind="$attrs" :class="cn(classes, flexRow(component), className)">
            <slot />
        </div>
    </div>
</template>
