<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <nav aria-label="breadcrumb" data-slot="breadcrumb" :class="cn(className)">
        <slot />
    </nav>
</template>
