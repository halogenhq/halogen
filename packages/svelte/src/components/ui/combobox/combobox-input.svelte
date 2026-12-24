<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import {
        ComboboxInput as ComboboxInputPrimitive,
        ComboboxTrigger as ComboboxTriggerPrimitive,
    } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps, Snippet } from 'svelte';
    import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import ComboboxClear from './combobox-clear.svelte';

    let {
        class: className,
        children,
        disabled = false,
        showTrigger = true,
        showClear = false,
        render,
        ...props
    }: ComponentProps<typeof ComboboxInputPrimitive> & {
        children?: Snippet;
        showTrigger?: boolean;
        showClear?: boolean;
    } = $props();
</script>

{#snippet control({ props }: { props: Record<string, unknown> })}
    <input
        {...props}
        data-slot="input-group-control"
        class="h-8 w-full min-w-0 flex-1 rounded-none border-0 border-input bg-transparent px-2.5 py-1 text-base shadow-none ring-0 transition-colors outline-none file:h-6 file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-0 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-transparent disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-0 aria-invalid:ring-destructive/20 md:text-sm dark:bg-transparent dark:disabled:bg-transparent dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40"
    />
{/snippet}

<InputGroup class={cn('w-auto', className)}>
    <ComboboxInputPrimitive {disabled} render={render ?? control} {...props} />
    <InputGroupAddon align="inline-end">
        {#if showTrigger}
            <ComboboxTriggerPrimitive
                class="group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent [&_svg:not([class*='size-'])]:size-4"
                {disabled}
            >
                {#snippet render({ props })}
                    <InputGroupButton size="icon-xs" variant="ghost" {...props}>
                        <ChevronDownIcon class="pointer-events-none size-4 text-muted-foreground" />
                    </InputGroupButton>
                {/snippet}
            </ComboboxTriggerPrimitive>
        {/if}
        {#if showClear}<ComboboxClear {disabled} />{/if}
    </InputGroupAddon>
    {@render children?.()}
</InputGroup>
