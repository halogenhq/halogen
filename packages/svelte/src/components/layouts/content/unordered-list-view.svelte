<script lang="ts">
    import type { UnorderedList } from '@halogenhq/core';

    let { component }: { component: UnorderedList } = $props();
</script>

<ul class="list-disc ps-5 text-sm marker:text-muted-foreground">
    {#each component.items as item, index (index)}<li>{item}</li>{/each}
</ul>
