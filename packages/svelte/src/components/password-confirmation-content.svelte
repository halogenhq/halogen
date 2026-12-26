<script lang="ts">
    import { confirmationDescription, type AskedConfirmation } from '@halogenhq/core/password-confirmation';
    import { useHttp } from '@inertiajs/svelte';
    import type { ChallengeAnswer, SendAnswer } from '@/components/multi-factor/challenge-answer.svelte';
    import PasswordConfirmationForm from '@/components/password-confirmation-form.svelte';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';

    // Each question starts over.
    let { question }: { question: AskedConfirmation } = $props();
    const t = useTranslator();
    let recovery = $state(false);
    const form = useHttp<ChallengeAnswer>({});
    const description = $derived(
        recovery ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(question.confirmation),
    );

    const send: SendAnswer = (answer, onError) => {
        const { confirmation, accept, refuse, choose } = question;
        form.transform(() => answer)
            .post(confirmation.url, {
                onSuccess: (_, { status }) => accept(status, toast),
                onError: () => {
                    onError();
                    if (answer.provider && confirmation.passkeyOptions) void choose(answer.provider, toast);
                },
            })
            .catch((failure: unknown) => refuse(failure, toast));
    };
    function chooseOther(provider: string) {
        form.clearErrors();
        void question.choose(provider, toast);
    }
</script>

<DialogHeader class="pe-8">
    <DialogTitle>{t('auth.password_confirmation.title')}</DialogTitle>
    {#if description}<DialogDescription>{t(description)}</DialogDescription>{/if}
</DialogHeader>
<PasswordConfirmationForm
    confirmation={question.confirmation}
    panelPath={question.panelPath}
    form={{ errors: form.errors, processing: form.processing || question.loading }}
    bind:recovery
    onSend={send}
    onResend={() => void question.resend(toast)}
    onChoose={chooseOther}
>
    {#snippet footer(button)}
        <DialogFooter>
            <Button type="button" variant="outline" onclick={question.dismiss}>{t('actions.cancel')}</Button>
            {#if button}<SubmitButton {...button.props}>{button.label}</SubmitButton>{/if}
        </DialogFooter>
    {/snippet}
</PasswordConfirmationForm>
