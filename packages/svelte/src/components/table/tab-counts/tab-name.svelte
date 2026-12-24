<script lang="ts">
    import type { TableTab } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';

    let { tab }: { tab: TableTab } = $props();
</script>

<span class="flex max-w-full min-w-0 items-center gap-1.5">
    {#if tab.icon}
        <Icon class="size-4 shrink-0 text-muted-foreground" name={tab.icon} aria-hidden="true" />
    {/if}
    <span class="truncate">{tab.label}</span>
</span>
