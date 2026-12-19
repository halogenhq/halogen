<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const t = useTranslator();
</script>

<template>
    <nav :aria-label="t('layout.breadcrumbs')" data-slot="breadcrumb" :class="cn(className)">
        <slot />
    </nav>
</template>
