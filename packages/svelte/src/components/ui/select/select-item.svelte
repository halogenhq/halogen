<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import { SelectItem as SelectItemPrimitive, SelectItemIndicator, SelectItemText } from '@ui-sdk/svelte/select';
    import type { ComponentProps, Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        children: content,
        ...props
    }: ComponentProps<typeof SelectItemPrimitive> & { children?: Snippet } = $props();
</script>

<SelectItemPrimitive
    class={cn(
        "relative flex w-full cursor-default items-center gap-1.5 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 *:[span]:last:flex *:[span]:last:items-center *:[span]:last:gap-2",
        className,
    )}
    {...props}
>
    {#snippet children()}
        <SelectItemText class="flex flex-1 shrink-0 gap-2 whitespace-nowrap" children={content} />
        <SelectItemIndicator class="pointer-events-none absolute end-2 flex size-4 items-center justify-center">
            <CheckIcon class="pointer-events-none" />
        </SelectItemIndicator>
    {/snippet}
</SelectItemPrimitive>
