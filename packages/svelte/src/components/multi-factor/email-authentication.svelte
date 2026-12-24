<script lang="ts">
    import type { EmailAuthenticationState } from '@halogenhq/core';
    import { Form, router } from '@inertiajs/svelte';
    import MailIcon from '@lucide/svelte/icons/mail';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import CodeField from './code-field.svelte';
    import Factor from './factor.svelte';
    import { VISIT } from './visit.svelte';

    // Turning them on takes a code mailed for it, which opening the dialog asks for.
    let { base, email }: { base: string; email: EmailAuthenticationState } = $props();
    const t = useTranslator();
    let enables = $state(false);
    let disables = $state(false);
    const send = () => router.post(`${base}/email/codes`, {}, VISIT);

    function enable() {
        enables = true;
        send();
    }
</script>

<Factor title={t('auth.multi_factor.email.label')} isEnabled={email.isEnabled}>
    {#snippet icon()}<MailIcon class="size-4" />{/snippet}
    {#if email.isEnabled}
        <Button variant="outline" onclick={() => (disables = true)}>{t('auth.multi_factor.disable')}</Button>
    {:else}
        <Button variant="outline" onclick={enable}>{t('auth.multi_factor.enable')}</Button>
    {/if}
    <ResponsiveDialog bind:open={enables}>
        <ResponsiveDialogContent>
            <DialogHeader>
                <DialogTitle>{t('auth.multi_factor.email.label')}</DialogTitle>
                <DialogDescription>{t('auth.multi_factor.email.enter_code')}</DialogDescription>
            </DialogHeader>
            <Form
                action={`${base}/email`}
                method="post"
                options={VISIT}
                resetOnError
                onSuccess={() => (enables = false)}
            >
                {#snippet children({ errors, processing })}
                    <FieldGroup>
                        <CodeField length={email.codeLength} error={errors.code} disabled={processing} />
                        <SubmitButton pending={processing} class="w-full">{t('auth.multi_factor.enable')}</SubmitButton>
                        <Button variant="link" onclick={send}>{t('auth.multi_factor.challenge.resend')}</Button>
                    </FieldGroup>
                {/snippet}
            </Form>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
    <ConfirmDialog
        bind:open={disables}
        title={t('auth.multi_factor.email.disable_heading')}
        submit={t('auth.multi_factor.disable')}
        danger
        onConfirm={() => router.delete(`${base}/email`, VISIT)}
    />
</Factor>
