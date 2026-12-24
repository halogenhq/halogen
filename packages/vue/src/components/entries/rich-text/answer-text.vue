<script setup lang="ts">
import { renderAnswer } from '@halogenhq/core/markdown';
import { computed } from 'vue';
import { usePanel } from '@/lib/panel-context';

// What the assistant wrote, drawn as its answers are: no image, no HTML and no link out of the panel.
const { source } = defineProps<{ source: string }>();

const panel = usePanel();
const html = computed(() => renderAnswer(source, panel.value.path));
</script>

<template>
    <div class="rich-content" v-html="html" />
</template>
