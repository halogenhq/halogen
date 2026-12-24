<script lang="ts">
    import type { FormStore } from '@halogenhq/core';
    import { resetLayoutProps, setLayoutProps } from '@inertiajs/svelte';
    import { AuthLink, AuthLinkButton } from '@/components/auth-link';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector } from '@/lib/use-form-store.svelte';

    // The same words whether or not an account matches, so that the page doesn't tell who has one. The form's values go
    // again as they are, and what the server refuses of them, such as a third request in a minute, shows here.
    let {
        store,
        email,
        loginUrl,
        send,
        onChangeAddress,
    }: {
        store: FormStore;
        email: string;
        loginUrl: string;
        send: (onSent: () => void) => void;
        onChangeAddress: () => void;
    } = $props();
    const t = useTranslator();
    // svelte-ignore state_referenced_locally
    const processing = useFormSelector(store, (form) => form.processing);
    // svelte-ignore state_referenced_locally
    const error = useFormSelector(store, (form) => Object.values(form.errors)[0]);
    let resent = $state(false);

    // The form took the focus with it.
    const takeFocus = (answer: HTMLElement) => answer.focus();

    $effect(() => {
        setLayoutProps({ title: t('auth.password_reset.sent.title'), description: undefined });
        return () => resetLayoutProps();
    });

    function resend() {
        resent = false;
        send(() => (resent = true));
    }
</script>

<FieldGroup>
    <FieldDescription {@attach takeFocus} tabindex={-1} class="wrap-anywhere outline-none">
        {t('auth.password_reset.sent.description', { email })}
    </FieldDescription>
    <div class="flex flex-col gap-2">
        <SubmitButton type="button" variant="outline" pending={processing.current} class="w-full" onclick={resend}>
            {t('auth.password_reset.sent.resend')}
        </SubmitButton>
        {#if error.current}<FieldError>{error.current}</FieldError>{/if}
        <FieldDescription role="status" class="empty:sr-only">
            {resent ? t('auth.password_reset.sent.resent') : ''}
        </FieldDescription>
    </div>
    <AuthLinkButton onclick={() => onChangeAddress()}>{t('auth.password_reset.sent.change')}</AuthLinkButton>
    <AuthLink href={loginUrl}>{t('auth.password_reset.request.back')}</AuthLink>
</FieldGroup>
