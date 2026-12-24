<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import StatusBadge from '@/components/patterns/status-badge.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// `chip` styles the badge that the eye reads, so that one hidden from it still names the environment to a screen reader.
const { chip, class: className } = defineProps<{ chip?: string; class?: HTMLAttributes['class'] }>();
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <span v-if="panel.environment" data-halogen-environment="badge" :class="cn('flex max-w-40 min-w-0', className)">
        <span class="sr-only">{{ t('layout.environment', { name: panel.environment.label }) }}</span>
        <span aria-hidden="true" :class="cn('flex min-w-0', chip)">
            <StatusBadge :color="panel.environment.color">{{ panel.environment.label }}</StatusBadge>
        </span>
    </span>
</template>
