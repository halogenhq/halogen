<script lang="ts">
    import type { AppAuthenticationState } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import SmartphoneIcon from '@lucide/svelte/icons/smartphone';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { useTranslator } from '@/lib/i18n';
    import AppSetUp from './app-set-up.svelte';
    import Factor from './factor.svelte';
    import RecoveryCodesRemaining from './recovery-codes-remaining.svelte';
    import { VISIT } from './visit.svelte';

    let { base, app, confirmUrl }: { base: string; app: AppAuthenticationState; confirmUrl: string } = $props();
    const t = useTranslator();
    let setsUp = $state(false);
    let regenerates = $state(false);
    let disables = $state(false);
</script>

{#snippet remaining()}
    <RecoveryCodesRemaining count={app.recoveryCodesRemaining} canRegenerate={!!app.canRegenerateRecoveryCodes} />
{/snippet}

<Factor
    title={t('auth.multi_factor.app.label')}
    isEnabled={app.isEnabled}
    details={app.isEnabled && app.isRecoverable ? remaining : undefined}
>
    {#snippet icon()}<SmartphoneIcon class="size-4" />{/snippet}
    {#if app.isEnabled}
        {#if app.isRecoverable && app.canRegenerateRecoveryCodes}
            <Button variant="outline" onclick={() => (regenerates = true)}>
                {t('auth.multi_factor.recovery_codes.regenerate')}
            </Button>
        {/if}
        <Button variant="outline" onclick={() => (disables = true)}>{t('auth.multi_factor.disable')}</Button>
    {:else}
        <Button variant="outline" onclick={() => (setsUp = true)}>{t('auth.multi_factor.app.set_up')}</Button>
    {/if}
    <ResponsiveDialog bind:open={setsUp}>
        <ResponsiveDialogContent>
            <AppSetUp {base} length={app.codeLength} {confirmUrl} onDone={() => (setsUp = false)} />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
    <ConfirmDialog
        bind:open={regenerates}
        title={t('auth.multi_factor.recovery_codes.regenerate')}
        description={t('auth.multi_factor.recovery_codes.regenerate_description')}
        submit={t('auth.multi_factor.recovery_codes.regenerate')}
        onConfirm={() => router.post(`${base}/app/recovery-codes`, {}, VISIT)}
    />
    <ConfirmDialog
        bind:open={disables}
        title={t('auth.multi_factor.app.disable_heading')}
        description={t('auth.multi_factor.app.disable_description')}
        submit={t('auth.multi_factor.disable')}
        danger
        onConfirm={() => router.delete(`${base}/app`, VISIT)}
    />
</Factor>
