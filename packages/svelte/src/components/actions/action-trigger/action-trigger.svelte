<script lang="ts">
    import { getContext } from 'svelte';
    import { Tip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { POPUP_CONTAINER, type PopupContainer } from './context';
    import DisabledTrigger from './disabled-trigger.svelte';
    import { drawTrigger, type ActionTriggerProps } from './draw';
    import DrawnButton from './drawn-button.svelte';
    import DrawnContent from './drawn-content.svelte';

    let { running, onRun, ...given }: ActionTriggerProps = $props();
    const panel = usePanel();
    const t = useTranslator();
    const container = getContext<PopupContainer | undefined>(POPUP_CONTAINER);
    const trigger = $derived(drawTrigger(given, t, panel.current.path));
    const button = $derived({
        action: given.action,
        trigger,
        running,
        disabled: given.state.disabled === true,
        onRun,
    });
</script>

{#if trigger.reason}
    <DisabledTrigger button={trigger.button} reason={trigger.reason} container={container?.()}>
        <DrawnContent {trigger} />
    </DisabledTrigger>
{:else if trigger.tooltip}
    <Tip text={trigger.tooltip} container={container?.()}>
        {#snippet render({ props })}<DrawnButton {...props} {...button} />{/snippet}
    </Tip>
{:else}
    <DrawnButton {...button} />
{/if}
