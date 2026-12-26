<script lang="ts">
    import { ActionModal } from '@/components/actions/action-modal';
    import ViewModal from '@/components/actions/view-modal.svelte';
    import type { ActionRunner } from './use-action-runner.svelte';

    // The modal of the action that the user opened.
    let { runner }: { runner: ActionRunner } = $props();
    const { session } = $derived(runner);
    const { opened, opening, open } = $derived(runner.shown.current);
    const change = (next: boolean) => session.setOpen(next);
</script>

{#key opening}
    {#if opened?.action.inModal}
        <ViewModal
            action={opened.action}
            resourceUrl={runner.options.resourceUrl}
            recordKey={opened.options.key ?? ''}
            record={opened.options.record}
            bind:open={() => open, change}
            finalFocus={session.finalFocus}
            onClosed={session.restoreFocus}
        />
    {:else if opened}
        <ActionModal
            action={opened.action}
            url={opened.url}
            name={opened.action.name}
            resourceUrl={runner.options.resourceUrl}
            slug={runner.options.slug}
            uploads={runner.options.uploads}
            options={opened.options}
            bind:open={() => open, change}
            finalFocus={session.finalFocus}
            onClosed={session.restoreFocus}
        />
    {/if}
{/key}
