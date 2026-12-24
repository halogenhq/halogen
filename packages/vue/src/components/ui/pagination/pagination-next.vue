<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import PaginationLink from './pagination-link.vue';

const { text = 'Next', class: className } = defineProps<{ text?: string; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <PaginationLink aria-label="Go to next page" size="default" :class="cn('pe-1.5!', className)"
        ><span class="hidden sm:block">{{ text }}</span><ChevronRightIcon data-icon="inline-end" class="rtl:rotate-180"
    /></PaginationLink>
</template>
