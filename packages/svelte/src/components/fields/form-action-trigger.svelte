<script module lang="ts">
    export type Place = 'hint' | 'affix' | 'row';
</script>

<script lang="ts">
    import type { FormAction, FormStore, RecordActionState } from '@halogenhq/core';
    import { ActionTrigger } from '@/components/actions/action-trigger';
    import { toast } from '@/lib/toast';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import AffixTrigger from './affix-trigger.svelte';
    import ConfirmationDialog from './confirmation-dialog.svelte';

    // While an action runs on the server, its trigger spins and the others wait.
    let {
        action,
        state: shown,
        store,
        place,
    }: { action: FormAction; state: RecordActionState; store: FormStore; place: Place } = $props();

    let confirming = $state(false);
    // svelte-ignore state_referenced_locally
    const runningAction = useFormSelector(store, (form) => form.runningAction);
    const running = $derived(runningAction.current === action.name);
    const waiting = $derived({
        ...shown,
        disabled: shown.disabled || (runningAction.current !== null && !running),
    });

    function onRun() {
        if (shown.authorizationNotification) void toast({ status: 'danger', title: shown.authorizationNotification });
        else if (action.requiresConfirmation) confirming = true;
        else store.runAction(action);
    }

    function onConfirm() {
        confirming = false;
        store.runAction(action);
    }
</script>

{#if place === 'affix'}
    <AffixTrigger {action} state={waiting} {running} {onRun} />
{:else}
    <ActionTrigger
        {action}
        state={waiting}
        view={place === 'hint' ? 'link' : 'button'}
        hint={place === 'hint'}
        {running}
        {onRun}
    />
{/if}
{#if action.requiresConfirmation}<ConfirmationDialog bind:open={confirming} {action} {onConfirm} />{/if}
