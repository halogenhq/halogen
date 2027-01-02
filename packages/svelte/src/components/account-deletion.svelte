<script module lang="ts">
    // The confirm page returns to the profile with it, which opens the dialog again.
    const RESUME = 'delete_account';
</script>

<script lang="ts">
    import type { AccountDeletionState } from '@halogenhq/core';
    import { confirmFirst } from '@halogenhq/core/password-confirmation';
    import { router } from '@inertiajs/svelte';
    import InfoIcon from '@lucide/svelte/icons/info';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { sectionId } from '@/components/fields/section.svelte';
    import { Button } from '@/components/patterns/button';
    import { Section } from '@/components/patterns/section';
    import { useTranslator } from '@/lib/i18n';
    import { useResumed } from '@/lib/use-resumed.svelte';

    // A denied user sees the reason in place of the button.
    let { state: deletion }: { state: AccountDeletionState } = $props();
    const t = useTranslator();
    let confirming = $state(false);
    useResumed(
        RESUME,
        () => !deletion.denial,
        () => (confirming = true),
    );
</script>

<Section id={sectionId(t('auth.account_deletion.title'))} aside title={t('auth.account_deletion.title')}>
    {#if deletion.denial}
        <p role="note" class="flex items-start gap-2 text-muted-foreground">
            <InfoIcon aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
            {deletion.denial}
        </p>
    {:else}
        <div class="flex gap-2">
            <Button variant="destructive" onclick={() => (confirming = true)}>
                {t('auth.account_deletion.action')}
            </Button>
        </div>
    {/if}
    <ConfirmDialog
        bind:open={confirming}
        title={t('auth.account_deletion.confirm.title')}
        description={t('auth.account_deletion.confirm.description')}
        submit={t('auth.account_deletion.action')}
        danger
        onConfirm={() =>
            confirmFirst({ requiresPasswordConfirmation: true }, () =>
                router.delete(deletion.url, { preserveScroll: true }),
            )
        }
    />
</Section>
