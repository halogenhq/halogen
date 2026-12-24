<script setup lang="ts">
import { renderMarkdown } from '@halogenhq/core/markdown';
import { withStoredBlocks } from '@halogenhq/core/rich-content';
import { computed, shallowRef, watchPostEffect } from 'vue';
import { useTranslator } from '@/lib/i18n';

// A chunk of its own, with core's Markdown.
const { source, markdown, blocksUrl } = defineProps<{
    source: string;
    markdown: boolean;
    // The server previews the text's custom blocks under it.
    blocksUrl?: string;
}>();
defineSlots<{ default: (scope: { html: string }) => unknown }>();

const t = useTranslator();
const html = computed(() => renderMarkdown(source, { markdown }));
const failed = computed(() => t('forms.fields.editor.block_failed'));
const drawn = shallowRef<{ html: string; withBlocks: string }>();
watchPostEffect((onCleanup) => {
    if (!blocksUrl) return;
    let current = true;
    const plain = html.value;
    void withStoredBlocks(blocksUrl, plain, failed.value).then((withBlocks) => {
        if (current) drawn.value = { html: plain, withBlocks };
    });
    onCleanup(() => (current = false));
});
</script>

<template>
    <slot :html="drawn?.html === html ? drawn.withBlocks : html" />
</template>
