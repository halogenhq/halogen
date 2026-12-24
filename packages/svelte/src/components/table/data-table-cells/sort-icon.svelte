<script lang="ts">
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import ArrowUpDownIcon from '@lucide/svelte/icons/arrow-up-down';

    let { direction }: { direction: false | 'asc' | 'desc' } = $props();
</script>

{#if direction === 'asc'}
    <ArrowUpIcon />
{:else if direction === 'desc'}
    <ArrowDownIcon />
{:else}
    <ArrowUpDownIcon
        class="text-muted-foreground opacity-0 group-hover/button:opacity-100 group-focus-visible/button:opacity-100"
    />
{/if}
