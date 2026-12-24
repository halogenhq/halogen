<script lang="ts">
    import { renderAnswer } from '@halogenhq/core/markdown';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The model writes Markdown, which core draws without images, HTML or links out of the panel.
    let { text }: { text: string } = $props();
    const panel = usePanel();
    const html = $derived(renderAnswer(text, panel.current.path));
</script>

<div class="rich-content">{@html html}</div>
