<script lang="ts">
    import type { ChangeParts } from '@halogenhq/core/activity';
    import PartsOfChange from '@/components/activity-timeline/parts-of-change.svelte';

    // Short labels beside their values, as wide as the longest label, up to half of the row.
    let { pairs }: { pairs: { name: string; label: string; value: string | ChangeParts }[] } = $props();
</script>

<dl class="grid grid-cols-[fit-content(50%)_1fr] gap-x-3 gap-y-1">
    {#each pairs as { name, label, value } (name)}
        <div class="contents">
            <dt class="wrap-anywhere text-muted-foreground">{label}</dt>
            <dd class="min-w-0 wrap-anywhere whitespace-pre-wrap text-foreground">
                {#if typeof value === 'string'}{value}{:else}<PartsOfChange parts={value} />{/if}
            </dd>
        </div>
    {/each}
</dl>
