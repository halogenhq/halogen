<script setup lang="ts">
import type { Widget } from '@halogenhq/core';
import Failed from './failed.vue';
import { SectionBody, SectionCard } from '@/components/patterns/section';

defineProps<{ widget: Widget; prop: string; framed?: boolean; error?: string }>();
</script>

<template>
    <Failed v-if="framed" :prop="prop" :error="error" />
    <SectionCard v-else>
        <SectionBody><Failed :prop="prop" :heading="widget.heading" :error="error" /></SectionBody>
    </SectionCard>
</template>
