<script lang="ts">
    import { linkCacheTags } from '@halogenhq/core';
    import PanelLink from '@/components/panel-link.svelte';
    import { Item, ItemContent, ItemTitle } from '@/components/ui/item';
    import { usePanel } from '@/lib/panel-context.svelte';

    const panel = usePanel();
    const items = $derived((panel.current.navigation ?? []).flatMap((group) => group.items));
</script>

<div class="grid grid-cols-[repeat(auto-fill,minmax(min(16rem,100%),1fr))] gap-4">
    {#each items as item (item.url)}
        <Item variant="outline" data-halogen-card="">
            {#snippet render({ props })}
                <PanelLink {...props} href={item.url} prefetch cacheTags={linkCacheTags(panel.current.path, item.url)}>
                    <ItemContent><ItemTitle>{item.label}</ItemTitle></ItemContent>
                </PanelLink>
            {/snippet}
        </Item>
    {/each}
</div>
