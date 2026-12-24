<script lang="ts" generics="T extends string">
    import { Toolbar, ToolbarSeparator } from '@ui-sdk/svelte/toolbar';
    import type { Snippet } from 'svelte';
    import { SharedTips } from '@/components/patterns/tip';

    // UI SDK's toolbar is one tab stop, the tool last focused.
    let { groups, label, tool: draw }: { groups: T[][]; label: string; tool: Snippet<[tool: T]> } = $props();
</script>

<SharedTips>
    <Toolbar aria-label={label} class="flex flex-wrap items-center gap-x-0.5 gap-y-1">
        {#each groups as group, index (index)}
            {#if index > 0}<ToolbarSeparator class="mx-0.5 w-px self-stretch bg-border" />{/if}
            {#each group as tool (tool)}{@render draw(tool)}{/each}
        {/each}
    </Toolbar>
</SharedTips>
