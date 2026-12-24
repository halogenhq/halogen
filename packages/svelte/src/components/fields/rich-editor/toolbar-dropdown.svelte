<script lang="ts">
    import type { ToolbarButtonGroup } from '@halogenhq/core';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import Icon from '@/components/icon.svelte';
    import MenuTool from './menu-tool.svelte';
    import { TOOL_ICONS } from './tool-icons';
    import ToolbarMenu from './toolbar-menu.svelte';
    import { useTools } from './tools.svelte';

    // The trigger shows the dropdown's fixed icon, or the icon of its tool that is on where the cursor is, or else of its
    // first tool.
    let { group }: { group: ToolbarButtonGroup } = $props();
    const tools = useTools();
    const ShownIcon = $derived(TOOL_ICONS[group.tools.find((tool) => tools.states[tool]?.active) ?? group.tools[0]]);
</script>

<ToolbarMenu
    name={group.label}
    class="gap-0.5 px-1.5"
    contentClass={group.textualButtons ? 'min-w-48' : 'grid min-w-0 grid-cols-4 gap-0.5'}
>
    {#snippet trigger()}
        {#if group.icon}
            <Icon name={group.icon} aria-hidden="true" />
        {:else}
            <ShownIcon aria-hidden="true" />
        {/if}
        <ChevronDownIcon aria-hidden="true" class="size-3 text-muted-foreground" />
    {/snippet}
    {#snippet children(opener)}
        {#each group.tools as tool (tool)}
            <MenuTool {tool} textual={!!group.textualButtons} {opener} />
        {/each}
    {/snippet}
</ToolbarMenu>
