<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { ComboboxTrigger as ComboboxTriggerPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, children: content, ...props }: ComponentProps<typeof ComboboxTriggerPrimitive> = $props();
</script>

<ComboboxTriggerPrimitive class={cn("[&_svg:not([class*='size-'])]:size-4", className)} {...props}>
    {#snippet children(state)}
        {@render content?.(state)}
        <ChevronDownIcon class="pointer-events-none size-4 text-muted-foreground" />
    {/snippet}
</ComboboxTriggerPrimitive>
