<script setup lang="ts">
import type { VNode } from 'vue';
import { RenderHook } from '@/components/render-hook';
import GuardedPart from './guarded-part.vue';

const { actions, resetKey } = defineProps<{ actions?: VNode; resetKey: string }>();
</script>

<template>
    <RenderHook hook="pageHeaderActionsBefore" />
    <GuardedPart v-if="actions" :part="actions" :reset-key="resetKey" />
    <RenderHook hook="pageHeaderActionsAfter" />
</template>
