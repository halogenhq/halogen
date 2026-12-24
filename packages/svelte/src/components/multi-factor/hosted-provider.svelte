<script lang="ts">
    import type { Action, MultiFactorAuthenticationProviderState } from '@halogenhq/core';
    import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import Factor from './factor.svelte';

    // Of the host's or a plugin's own, such as codes by text message. The server offers the user its actions, such as
    // setting it up.
    let { base, provider }: { base: string; provider: MultiFactorAuthenticationProviderState } = $props();
    const url = $derived(`${base}/${encodeURIComponent(provider.id)}`);
    const runner = useActionRunner(() => ({ slug: provider.id, resourceUrl: url }));
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
</script>

<Factor title={provider.label} isEnabled={provider.isEnabled}>
    {#snippet icon()}<ShieldCheckIcon class="size-4" />{/snippet}
    {#each provider.actions ?? [] as action (action.name)}
        <Button
            type="button"
            variant={action.color === 'danger' ? 'destructive' : 'outline'}
            disabled={runner.running === endpoint(action)}
            onclick={(event) => runner.run(action, endpoint(action), event.currentTarget as HTMLElement)}
        >
            {#if action.icon}<Icon name={action.icon} />{/if}
            {action.label}
        </Button>
    {/each}
    <ActionRunnerModal {runner} />
</Factor>
