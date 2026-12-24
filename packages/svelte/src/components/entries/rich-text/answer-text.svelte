<script lang="ts">
    import { renderAnswer } from '@halogenhq/core/markdown';
    import { usePanel } from '@/lib/panel-context.svelte';

    // What the assistant wrote, drawn as its answers are: no image, no HTML and no link out of the panel.
    let { source }: { source: string } = $props();
    const panel = usePanel();
</script>

<!-- eslint-disable-next-line svelte/no-at-html-tags -->
<div class="rich-content">{@html renderAnswer(source, panel.current.path)}</div>
