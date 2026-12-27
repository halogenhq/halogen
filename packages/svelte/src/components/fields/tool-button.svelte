<script module lang="ts">
    import { toggleVariants } from '@/components/ui/toggle';
    import { cn } from '@/lib/cn';

    // Dimmed while the tool is unavailable. On a coarse pointer a tool is a target high, and keeps its width, at which a
    // phone's toolbar still shows its first group of tools.
    export const toolClass = cn(
        toggleVariants({ size: 'sm' }),
        'focus-visible:ring-ring/50 aria-disabled:opacity-50 pointer-coarse:h-11',
    );
</script>

<script lang="ts">
    import { Toggle } from '@ui-sdk/svelte/toggle';
    import { ToolbarButton } from '@ui-sdk/svelte/toolbar';
    import type { Snippet } from 'svelte';
    import { NameTip } from '@/components/patterns/tip';

    // A toggle while it says whether its format is on, or else a button. One that is unavailable, such as undo with
    // nothing to undo, stays focusable, as a toolbar's items do.
    let {
        label,
        keys,
        pressed,
        unavailable,
        onRun,
        children: icon,
    }: {
        label: string;
        // Its shortcut, in UI SDK's syntax.
        keys?: string;
        pressed?: boolean;
        unavailable?: boolean;
        onRun: () => void;
        children: Snippet;
    } = $props();

    // A press on a tool would otherwise move the focus away from the editor's selection.
    const onmousedown = (event: MouseEvent) => event.preventDefault();
</script>

<NameTip name={label} {keys} {onmousedown}>
    {#snippet render({ props })}
        {#if pressed !== undefined}
            <Toggle {...props} bind:pressed={() => pressed, onRun} disabled={unavailable} class={toolClass}>
                {@render icon()}
            </Toggle>
        {:else}
            <ToolbarButton {...props} onclick={onRun} disabled={unavailable} class={toolClass}>
                {@render icon()}
            </ToolbarButton>
        {/if}
    {/snippet}
</NameTip>
