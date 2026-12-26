<script lang="ts">
    import type { PasswordConfirmation } from '@halogenhq/core';
    import {
        acceptConfirmation,
        chooseConfirmation,
        confirmationDescription,
        dismissConfirmation,
        refuseConfirmation,
        resendConfirmationCode,
    } from '@halogenhq/core/password-confirmation';
    import { useHttp } from '@inertiajs/svelte';
    import { AuthLinkButton } from '@/components/auth-link';
    import type { ChallengeAnswer, SendAnswer } from '@/components/multi-factor/challenge-answer.svelte';
    import PasswordConfirmationForm from '@/components/password-confirmation-form.svelte';
    import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';

    // Each time the dialog opens it starts over.
    let {
        confirmation,
        panelPath,
        loading,
    }: { confirmation: PasswordConfirmation; panelPath: string; loading: boolean } = $props();
    const t = useTranslator();
    let recovery = $state(false);
    const form = useHttp<ChallengeAnswer>({});
    const description = $derived(
        recovery ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(confirmation),
    );

    const send: SendAnswer = (answer, onError) => {
        form.transform(() => answer)
            .post(confirmation.url, {
                onSuccess: acceptConfirmation,
                onError: () => {
                    onError();
                    if (answer.provider && confirmation.passkeyOptions) void chooseConfirmation(answer.provider, toast);
                },
            })
            .catch((failure: unknown) => refuseConfirmation(failure, toast));
    };
    function choose(provider: string) {
        form.clearErrors();
        void chooseConfirmation(provider, toast);
    }
</script>

<DialogHeader class="pe-8">
    <DialogTitle>{t('auth.password_confirmation.title')}</DialogTitle>
    {#if description}<DialogDescription>{t(description)}</DialogDescription>{/if}
</DialogHeader>
<PasswordConfirmationForm
    {confirmation}
    {panelPath}
    form={{ errors: form.errors, processing: form.processing || loading }}
    bind:recovery
    onSend={send}
    onResend={() => void resendConfirmationCode(toast)}
    onChoose={choose}
/>
<AuthLinkButton onclick={dismissConfirmation}>{t('actions.cancel')}</AuthLinkButton>
