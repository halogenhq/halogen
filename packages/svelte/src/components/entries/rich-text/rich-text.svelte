<script lang="ts">
    import { renderMarkdown } from '@halogenhq/core/markdown';
    import { withStoredBlocks } from '@halogenhq/core/rich-content';
    import type { Snippet } from 'svelte';
    import { useTranslator } from '@/lib/i18n';

    // A chunk of its own, with core's Markdown.
    let {
        source,
        markdown,
        blocksUrl,
        children,
    }: {
        source: string;
        markdown: boolean;
        // The server previews the text's custom blocks under it.
        blocksUrl?: string;
        children: Snippet<[html: string]>;
    } = $props();
    const t = useTranslator();
    const html = $derived(renderMarkdown(source, { markdown }));
    const failed = $derived(t('forms.fields.editor.block_failed'));
    let drawn = $state.raw<{ html: string; withBlocks: string }>();

    $effect(() => {
        if (!blocksUrl) return;
        let current = true;
        const plain = html;
        void withStoredBlocks(blocksUrl, plain, failed).then((withBlocks) => {
            if (current) drawn = { html: plain, withBlocks };
        });
        return () => (current = false);
    });
</script>

{@render children(drawn?.html === html ? drawn.withBlocks : html)}
