<script lang="ts">
    import type { IconEntry } from '@halogenhq/core';
    import type { IconFormat } from '@halogenhq/core/value-look';
    import { IconValue } from '@/components/columns/icon-column';
    import { cn } from '@/lib/cn';

    let { component, value }: { component: IconEntry; value: unknown } = $props();
    const format = $derived<IconFormat>({ ...component, size: component.size ?? 'lg', labelBooleans: true });
    const items = $derived(Array.isArray(value) && !component.boolean && value.length ? value : null);
</script>

{#if items}
    <div class={cn('flex items-center gap-2 text-sm text-foreground', component.wrap && 'flex-wrap')}>
        {#each items as item, index (index)}
            <IconValue {format} value={item} placeholder={component.placeholder} />
        {/each}
    </div>
{:else}
    <div class="flex text-sm text-foreground">
        <IconValue {format} {value} placeholder={component.placeholder} />
    </div>
{/if}
