<script lang="ts">
    import { insertMergeTag, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
    import Icon from '@/components/icon.svelte';
    import { DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { useTools } from './tools.svelte';

    let { tool }: { tool: 'customBlocks' | 'mergeTags' } = $props();
    const t = useTranslator();
    const tools = useTools();
</script>

<DropdownMenuGroup>
    <DropdownMenuLabel>{t(RICH_TEXT_TOOLS[tool].label)}</DropdownMenuLabel>
    {#if tool === 'customBlocks'}
        {#each tools.blocks as block (block.id)}
            <DropdownMenuItem onSelect={() => tools.insertBlock(block)}>
                {#if block.icon}<Icon name={block.icon} aria-hidden="true" />{/if}
                {block.label}
            </DropdownMenuItem>
        {/each}
    {:else}
        {#each tools.mergeTags as tag (tag.name)}
            <DropdownMenuItem onSelect={() => insertMergeTag(tools.editor, tag)}>{tag.label}</DropdownMenuItem>
        {/each}
    {/if}
</DropdownMenuGroup>
