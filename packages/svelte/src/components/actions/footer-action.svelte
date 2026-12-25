<script lang="ts">
    import type { Action } from '@halogenhq/core';
    import { actionLabel } from '@halogenhq/core/action-items';
    import { DisabledTrigger } from '@/components/actions/action-trigger';
    import { ActionIcon } from '@/components/actions/builtin-actions';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let {
        action,
        disabled,
        reason,
        onRun,
    }: {
        action: Action;
        disabled: boolean;
        // Why the record disables it.
        reason?: string;
        onRun: (trigger: HTMLElement) => void;
    } = $props();
    const t = useTranslator();
</script>

{#if reason !== undefined}
    <DisabledTrigger button={{ type: 'button', size: 'md' }} {reason}>
        <ActionIcon {action} labelled />{actionLabel(action, t)}
    </DisabledTrigger>
{:else}
    <Button
        type="button"
        variant="outline"
        {disabled}
        onclick={(event: MouseEvent) => onRun(event.currentTarget as HTMLElement)}
    >
        <ActionIcon {action} labelled />{actionLabel(action, t)}
    </Button>
{/if}
