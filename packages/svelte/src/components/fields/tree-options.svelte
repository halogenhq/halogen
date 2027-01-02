<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { TreeGroup, TreeItem, TreeItemIndicator, TreeItemLabel, type TreeItemData } from '@ui-sdk/svelte/tree';
    import TreeOptions from './tree-options.svelte';

    let { items }: { items: TreeItemData[] } = $props();
</script>

{#each items as item (item.value)}
    <TreeItem value={item.value} class="outline-none [&:focus-visible>[data-slot=tree-label]]:bg-accent">
        <TreeItemLabel class="group/label flex items-center gap-1 rounded-md px-2 py-1.5 text-sm hover:bg-accent">
            {#if item.children}
                <TreeItemIndicator class="text-muted-foreground data-expanded:rotate-90">
                    <ChevronRightIcon class="size-4 rtl:-scale-x-100" />
                </TreeItemIndicator>
            {:else}
                <span class="size-4 shrink-0"></span>
            {/if}
            {item.label}
            <CheckIcon aria-hidden="true" class="ms-auto hidden size-4 group-data-[selected]/label:block" />
        </TreeItemLabel>
        {#if item.children}
            <TreeGroup class="ps-4"><TreeOptions items={item.children} /></TreeGroup>
        {/if}
    </TreeItem>
{/each}
