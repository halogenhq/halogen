<script lang="ts">
    import {
        CommandGroup as CommandGroupPrimitive,
        CommandGroupLabel as CommandGroupLabelPrimitive,
    } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        heading,
        children: content,
        ...props
    }: ComponentProps<typeof CommandGroupPrimitive> & {
        heading?: string;
    } = $props();
</script>

<CommandGroupPrimitive
    class={cn(
        'overflow-hidden p-1 text-foreground **:[[cmdk-group-heading]]:px-2 **:[[cmdk-group-heading]]:py-1.5 **:[[cmdk-group-heading]]:text-xs **:[[cmdk-group-heading]]:font-medium **:[[cmdk-group-heading]]:text-muted-foreground',
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {#if heading}
            <CommandGroupLabelPrimitive cmdk-group-heading="">
                {heading}
            </CommandGroupLabelPrimitive>
        {/if}
        {@render content?.(state)}
    {/snippet}
</CommandGroupPrimitive>
