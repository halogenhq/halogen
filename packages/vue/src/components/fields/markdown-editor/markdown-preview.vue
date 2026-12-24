<script setup lang="ts">
import { isBlankText } from '@halogenhq/core';
import { renderMarkdown } from '@halogenhq/core/markdown';
import { withImageSources } from '@halogenhq/core/rich-content';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';

// An image that this page attached shows from its file, whose local URL goes in after the sanitizer, which drops such
// URLs.
const { markdown, previews } = defineProps<{ markdown: string; previews: Map<string, string> }>();
const t = useTranslator();
const html = computed(() => withImageSources(renderMarkdown(markdown), previews));
</script>

<template>
    <p v-if="isBlankText(markdown)" class="text-sm text-muted-foreground">
        {{ t('forms.fields.editor.nothing_to_preview') }}
    </p>
    <!-- eslint-disable-next-line vue/no-v-html -- `renderMarkdown` sanitizes it -->
    <div v-else class="rich-content" v-html="html" />
</template>
