<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = '[&>svg]:size-3.5';
</script>

<template>
    <li data-slot="breadcrumb-separator" role="presentation" aria-hidden="true" :class="cn(classes, className)">
        <slot><ChevronRightIcon class="rtl:rotate-180" aria-hidden="true" /></slot>
    </li>
</template>
