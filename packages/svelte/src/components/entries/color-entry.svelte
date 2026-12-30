<script lang="ts">
    import type { ColorEntry } from '@halogenhq/core';
    import { colorsOf } from '@halogenhq/core/value-look';
    import { ColorSwatches } from '@/components/columns/color-column';
    import { NARROW_VALUES } from '@/components/columns/image-column';
    import { cn } from '@/lib/cn';

    let { component, value }: { component: ColorEntry; value: unknown } = $props();
    const colors = $derived(colorsOf(value));
</script>

{#if colors.length === 0}
    <p class="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>
{:else}
    <div class={cn('flex min-h-5 items-center text-foreground', NARROW_VALUES)}>
        <ColorSwatches {colors} wrap={component.wrap} />
    </div>
{/if}
