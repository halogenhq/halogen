<script lang="ts">
    import { getContext, type ComponentProps } from 'svelte';
    import Content from '@/components/content.svelte';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import type { Content as Said } from '@/types';
    import { SHARED_TIPS, type SharedTipControllers } from './context';

    type Trigger = ComponentProps<typeof TooltipTrigger>;

    let {
        text,
        type,
        render,
        container,
        ...trigger
    }: {
        text: Said;
        // Whether the text names its trigger, which has no name of its own, or describes it.
        type?: 'label' | 'description';
        // Where the tooltip renders, when a place can't hold it beside its trigger.
        container?: HTMLElement;
    } & Omit<Trigger, 'controller' | 'payload' | 'type'> &
        Pick<Trigger, 'render'> = $props();
    const shared = getContext<SharedTipControllers | undefined>(SHARED_TIPS);
    const id = $props.id();

    // A shared tooltip refers to the trigger that opened it alone, so each one is named or described by its own copy.
    const referring = (props: object) => ({
        ...props,
        'aria-describedby': undefined,
        [type === 'label' ? 'aria-labelledby' : 'aria-describedby']: id,
    });
</script>

{#snippet referred({ props, state, children }: Parameters<NonNullable<Trigger['render']>>[0])}
    {#if render}
        {@render render({ props: referring(props), state, children })}
    {:else}
        <button {...referring(props)}>{@render children?.(state)}</button>
    {/if}
{/snippet}

{#if shared}
    <TooltipTrigger controller={shared.tip} payload={text} {...trigger} render={referred} />
    <span {id} hidden><Content of={text} /></span>
{:else}
    <Tooltip {type}>
        <TooltipTrigger {...trigger} {render} />
        <TooltipContent {container}><Content of={text} /></TooltipContent>
    </Tooltip>
{/if}
