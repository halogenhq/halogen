<script setup lang="ts">
import type { Panel } from '@halogenhq/core';
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { panel, class: className } = defineProps<{ panel: Panel; class?: HTMLAttributes['class'] }>();
const style = computed(() => ({ height: panel.brandLogoHeight ?? '1.5rem' }));
</script>

<template>
    <img
        :src="panel.brandLogo ?? undefined"
        :alt="panel.brandName"
        :style="style"
        :class="cn('w-auto', panel.darkModeBrandLogo && 'dark:hidden', className)"
    />
    <img
        v-if="panel.darkModeBrandLogo"
        :src="panel.darkModeBrandLogo"
        :alt="panel.brandName"
        :style="style"
        :class="cn('hidden w-auto dark:block', className)"
    />
</template>
