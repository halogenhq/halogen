<script setup lang="ts">
import { renderAnswer } from '@halogenhq/core/markdown';
import { computed } from 'vue';
import { usePanel } from '@/lib/panel-context';

// The model writes Markdown, which core draws without images, HTML or links out of the panel.
const { text } = defineProps<{ text: string }>();
const panel = usePanel();
const html = computed(() => renderAnswer(text, panel.value.path));
</script>

<template>
    <div class="rich-content" v-html="html" />
</template>
