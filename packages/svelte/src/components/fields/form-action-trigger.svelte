<script module lang="ts">
    export type Place = 'hint' | 'affix' | 'row';
</script>

<script lang="ts">
    import { resetFailedParts, type FormAction, type FormStore, type RecordActionState } from '@halogenhq/core';
    import { hasForm } from '@halogenhq/core/action-run';
    import { ActionModal } from '@/components/actions/action-modal';
    import { ActionTrigger } from '@/components/actions/action-trigger';
    import { InCard } from '@/components/patterns/section';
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
    // Each opening draws the modal anew, also where the last one's code didn't load, which left it open.
    let modal = $state.raw<{ trigger: HTMLElement }>();
    let modalOpen = $state(false);
    const finalFocus = () => (modal?.trigger.isConnected ? modal.trigger : null);
    // svelte-ignore state_referenced_locally
    const runningAction = useFormSelector(store, (form) => form.runningAction);
    const running = $derived(runningAction.current === action.name);
    const waiting = $derived({
        ...shown,
        disabled: shown.disabled || (runningAction.current !== null && !running),
    });

    function onRun(trigger: HTMLElement) {
        if (shown.authorizationNotification) void toast({ status: 'danger', title: shown.authorizationNotification });
        else if (hasForm(action)) {
            resetFailedParts();
            modal = { trigger };
            modalOpen = true;
        } else if (action.requiresConfirmation) confirming = true;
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
{#if modal}
    {#key modal}
        <InCard value={false}>
            <ActionModal
                bind:open={modalOpen}
                {action}
                url=""
                name={action.name}
                resourceUrl=""
                slug=""
                options={{ form: store }}
                {finalFocus}
                onClosed={() => (modal = undefined)}
            />
        </InCard>
    {/key}
{/if}
{#if action.requiresConfirmation && !hasForm(action)}<ConfirmationDialog
        bind:open={confirming}
        {action}
        {onConfirm}
    />{/if}
