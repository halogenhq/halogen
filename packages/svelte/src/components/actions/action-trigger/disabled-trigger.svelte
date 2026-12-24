<script lang="ts">
    import type { Snippet } from 'svelte';
    import ActionButton from '@/components/patterns/action-button.svelte';
    import { Reason } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';
    import type { TriggerButtonProps } from './draw';

    // A disabled trigger stays focusable and says why.
    let {
        button,
        reason,
        container,
        children: content,
    }: { button: TriggerButtonProps; reason: string; container?: HTMLElement; children: Snippet } = $props();
</script>

<Reason text={reason} {container}>
    {#snippet render({ props })}
        <ActionButton
            {...button}
            {...props}
            aria-disabled="true"
            class={cn(button.class, 'cursor-not-allowed opacity-50')}
        >
            {@render content()}
        </ActionButton>
    {/snippet}
</Reason>
