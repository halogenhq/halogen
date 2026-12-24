<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { ComboboxClear as ComboboxClearPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof ComboboxClearPrimitive>;

    let { class: className, children, render, ...props }: Props = $props();
</script>

{#snippet button({ props, state, children }: Parameters<NonNullable<Props['render']>>[0])}
    <InputGroupButton variant="ghost" size="icon-xs" {...props}>{@render children?.(state)}</InputGroupButton>
{/snippet}

{#snippet icon()}<XIcon class="pointer-events-none" />{/snippet}

<ComboboxClearPrimitive render={render ?? button} class={cn(className)} {...props} children={children ?? icon} />
