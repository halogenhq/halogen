<script setup lang="ts">
import { computed } from 'vue';
import { usePanel } from '@/lib/panel-context';
import AssistantPlace from './assistant-place.vue';
import { keysOf } from './owners';

// The assistant's place in the persistent layout, its shortcut and what the page offers to share. A panel without an
// assistant, or a user who may not open it, has none of them.
const panel = usePanel();
const assistant = computed(() => panel.value.assistant);
</script>

<template>
    <AssistantPlace v-if="assistant" :keys="keysOf(assistant)" :description="assistant.description" />
</template>
