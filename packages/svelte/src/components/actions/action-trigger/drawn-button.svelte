<script lang="ts">
    import type { Action } from '@halogenhq/core';
    import { startsAction } from '@/components/actions/action-chunks';
    import ActionButton from '@/components/patterns/action-button.svelte';
    import type { DrawnTrigger } from './draw';
    import DrawnContent from './drawn-content.svelte';
    import LinkElement from './link-element.svelte';

    let {
        action,
        trigger,
        running,
        disabled,
        onRun,
        ...rest
    }: {
        action: Action;
        trigger: DrawnTrigger;
        running: boolean;
        disabled: boolean;
        onRun: (trigger: HTMLElement) => void;
        [name: string]: unknown;
    } = $props();
    const { link } = $derived(trigger);
</script>

{#if link}
    <ActionButton {...trigger.button} {...rest}>
        {#snippet render({ props }: { props: object })}
            <LinkElement {...props} {link}><DrawnContent {trigger} /></LinkElement>
        {/snippet}
    </ActionButton>
{:else}
    <ActionButton
        {...trigger.button}
        {...rest}
        {...startsAction(action)}
        pending={running || undefined}
        {disabled}
        focusableWhenDisabled
        onclick={(event: MouseEvent) => onRun(event.currentTarget as HTMLElement)}
    >
        <DrawnContent {trigger} />
    </ActionButton>
{/if}
