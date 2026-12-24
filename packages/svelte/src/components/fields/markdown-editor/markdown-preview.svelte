<script lang="ts">
    import { isBlankText } from '@halogenhq/core';
    import { renderMarkdown } from '@halogenhq/core/markdown';
    import { withImageSources } from '@halogenhq/core/rich-content';
    import { useTranslator } from '@/lib/i18n';

    // An image that this page attached shows from its file, whose local URL goes in after the sanitizer, which drops
    // such URLs.
    let { markdown, previews }: { markdown: string; previews: Map<string, string> } = $props();
    const t = useTranslator();
    const html = $derived(withImageSources(renderMarkdown(markdown), previews));
</script>

{#if isBlankText(markdown)}
    <p class="text-sm text-muted-foreground">{t('forms.fields.editor.nothing_to_preview')}</p>
{:else}
    <!-- eslint-disable-next-line svelte/no-at-html-tags -- `renderMarkdown` sanitizes it -->
    <div class="rich-content">{@html html}</div>
{/if}
