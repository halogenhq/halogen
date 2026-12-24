<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const container = 'relative w-full overflow-x-auto';
const classes = 'w-full caption-bottom text-sm';
</script>

<template>
    <div data-slot="table-container" :class="container">
        <table v-bind="$attrs" data-slot="table" :class="cn(classes, className)">
            <slot />
        </table>
    </div>
</template>
