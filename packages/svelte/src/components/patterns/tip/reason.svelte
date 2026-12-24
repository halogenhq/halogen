<script lang="ts">
    import { getContext, type ComponentProps } from 'svelte';
    import { Popover, PopoverTrigger } from '@/components/ui/popover';
    import { REASON_DELAY, SHARED_TIPS, type SharedTipControllers } from './context';
    import ReasonContent from './reason-content.svelte';

    // Why a trigger is disabled, which its description says, and a popover that a tap or Enter opens too, since a touch
    // screen shows no tooltip.
    let {
        text,
        render,
        container,
        children,
    }: Pick<ComponentProps<typeof PopoverTrigger>, 'render' | 'children'> & {
        text: string;
        container?: HTMLElement;
    } = $props();
    const shared = getContext<SharedTipControllers | undefined>(SHARED_TIPS);
    const id = $props.id();
</script>

{#snippet trigger()}
    <PopoverTrigger controller={shared?.reason} payload={text} aria-describedby={id} {render} {children} />
    <span {id} hidden>{text}</span>
{/snippet}

{#if shared}
    {@render trigger()}
{:else}
    <Popover openOnHover delay={REASON_DELAY}>
        {@render trigger()}
        <ReasonContent {container}>{text}</ReasonContent>
    </Popover>
{/if}
