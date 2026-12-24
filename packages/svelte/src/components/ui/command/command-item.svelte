<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import { CommandItem as CommandItemPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, children: content, ...props }: ComponentProps<typeof CommandItemPrimitive> = $props();
</script>

<CommandItemPrimitive
    class={cn(
        "group/command-item relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-hidden select-none in-data-[slot=dialog-content]:rounded-lg! data-highlighted:bg-muted data-highlighted:text-foreground data-selected:bg-muted data-selected:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 data-highlighted:*:[svg]:text-foreground data-selected:*:[svg]:text-foreground",
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        <CheckIcon
            class="ms-auto opacity-0 group-has-data-[slot=command-shortcut]/command-item:hidden group-data-[checked=true]/command-item:opacity-100"
        />
    {/snippet}
</CommandItemPrimitive>
