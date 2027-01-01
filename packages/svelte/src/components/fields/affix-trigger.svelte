<script lang="ts">
    import type { FormAction, RecordActionState } from '@halogenhq/core';
    import { actionLabel } from '@halogenhq/core/action-items';
    import { hasForm } from '@halogenhq/core/action-run';
    import { startsAction } from '@/components/actions/action-chunks';
    import { ActionIcon } from '@/components/actions/builtin-actions';
    import { PendingLabel } from '@/components/patterns/button';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { useTranslator } from '@/lib/i18n';

    // A disabled one stays focusable, so that its tooltip can tell why.
    let {
        action,
        state,
        running,
        onRun,
    }: { action: FormAction; state: RecordActionState; running: boolean; onRun: (trigger: HTMLElement) => void } =
        $props();
    const t = useTranslator();
    const label = $derived(actionLabel(action, t));
    const iconOnly = $derived(action.view === 'iconButton' || (!action.view && !!action.icon));
    const tooltip = $derived(state.tooltip ?? action.tooltip ?? (iconOnly ? label : undefined));
</script>

{#snippet trigger(props: object)}
    <InputGroupButton
        {...props}
        {...hasForm(action) ? startsAction(action) : undefined}
        onclick={(event: MouseEvent) => onRun(event.currentTarget as HTMLElement)}
        size={iconOnly ? 'icon-xs' : 'xs'}
        aria-label={iconOnly ? label : undefined}
        disabled={state.disabled === true || running}
        focusableWhenDisabled
        aria-busy={running || undefined}
        class="data-disabled:cursor-not-allowed data-disabled:opacity-50"
    >
        <PendingLabel pending={running}>
            <ActionIcon {action} />
            {#if !iconOnly}{label}{/if}
        </PendingLabel>
    </InputGroupButton>
{/snippet}

{#if tooltip}
    <Tooltip>
        <TooltipTrigger>
            {#snippet render({ props })}{@render trigger(props)}{/snippet}
        </TooltipTrigger>
        <TooltipContent>{tooltip}</TooltipContent>
    </Tooltip>
{:else}
    {@render trigger({})}
{/if}
