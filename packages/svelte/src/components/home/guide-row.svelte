<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Item, ItemContent, ItemTitle } from '@/components/ui/item';
    import CopyButton from './copy-button.svelte';

    // Its text is a command or a file to copy.
    let { title, text, children }: { title: string; text: string; children?: Snippet } = $props();
</script>

<Item class="flex-nowrap rounded-none border-0 border-t border-border py-3 ps-4 pe-7">
    <ItemContent class="min-w-0">
        <ItemTitle>{title}</ItemTitle>
        {@render children?.()}
        <code class="font-mono text-xs wrap-anywhere text-muted-foreground">{text}</code>
    </ItemContent>
    <CopyButton {text} />
</Item>
