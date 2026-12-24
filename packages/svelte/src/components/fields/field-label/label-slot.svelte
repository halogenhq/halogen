<script lang="ts">
    import { colorClass, type FieldSlot } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import { cn } from '@/lib/cn';
    import NoteHtml from './note-html.svelte';

    let { content }: { content: Exclude<FieldSlot, { type: 'characterCount' }> } = $props();
</script>

<span
    class={cn(
        'inline-flex items-center gap-1 text-sm',
        content.color ? colorClass(content.color, 'text') : 'text-muted-foreground',
    )}
>
    {#if content.icon}<Icon name={content.icon} aria-hidden="true" class="size-3.5" />{/if}
    {#if content.html}<NoteHtml html={content.html} />{:else}{content.text}{/if}
</span>
