<script lang="ts">
    import type { SavedScreen } from '@halogenhq/core';
    import SavedScreenRow from '@/components/saved-screen-row.svelte';
    import { Card, CardContent } from '@/components/ui/card';
    import { ItemGroup, ItemSeparator } from '@/components/ui/item';

    let { screens }: { screens: SavedScreen[] } = $props();
</script>

<Card>
    <CardContent>
        <ItemGroup>
            {#each screens as screen, index (screen.id)}
                {#if index > 0}<ItemSeparator class="my-0" />{/if}
                <div role="listitem"><SavedScreenRow {screen} /></div>
            {/each}
        </ItemGroup>
    </CardContent>
</Card>
