<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { ComboboxChip as ComboboxChipPrimitive, ComboboxChipRemove } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        children: content,
        showRemove = true,
        ...props
    }: ComponentProps<typeof ComboboxChipPrimitive> & { showRemove?: boolean } = $props();
</script>

<ComboboxChipPrimitive
    class={cn(
        'flex h-[calc(--spacing(5.25))] w-fit items-center justify-center gap-1 rounded-sm bg-muted px-1.5 text-xs font-medium whitespace-nowrap text-foreground has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50 has-data-[slot=button]:pe-0 has-data-[slot=combobox-chip-remove]:pe-0',
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        {#if showRemove}
            <ComboboxChipRemove class="-ms-1 opacity-50 hover:opacity-100" aria-label="Remove">
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-xs" {...props}><XIcon class="pointer-events-none" /></Button>
                {/snippet}
            </ComboboxChipRemove>
        {/if}
    {/snippet}
</ComboboxChipPrimitive>
