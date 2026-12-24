<script setup lang="ts">
import { ChevronLeftIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import PaginationLink from './pagination-link.vue';

const { text = 'Previous', class: className } = defineProps<{ text?: string; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <PaginationLink aria-label="Go to previous page" size="default" :class="cn('ps-1.5!', className)"
        ><ChevronLeftIcon data-icon="inline-start" class="rtl:rotate-180" /><span class="hidden sm:block">{{
            text
        }}</span></PaginationLink
    >
</template>
