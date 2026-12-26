<script module lang="ts">
    import { translator, type AuthConfirmPasswordProps, type SharedProps } from '@halogenhq/core';
    import { confirmationDescription } from '@halogenhq/core/password-confirmation';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: AuthConfirmPasswordProps & SharedProps): PageLayout => {
        const t = translator(props);
        const description = confirmationDescription(props);
        return [
            AuthLayout,
            { title: t('auth.password_confirmation.title'), description: description && t(description) },
        ];
    };
</script>

<script lang="ts">
    import { AuthLink } from '@/components/auth-link';
    import { resendCode, useChallengeVisit } from '@/components/multi-factor/challenge-answer.svelte';
    import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code.svelte';
    import PasswordConfirmationForm from '@/components/password-confirmation-form.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // A logged-in user confirms it's them before a visit that requires it. The server then returns to the page that the
    // visit came from, as "Cancel" does.
    let confirmation: AuthConfirmPasswordProps = $props();
    const panel = usePanel();
    const t = useTranslator();
    const recovery = useRecoveryCode();
    const { form, send } = useChallengeVisit(() => confirmation.url);
</script>

<PasswordConfirmationForm
    {confirmation}
    panelPath={panel.current.path}
    {form}
    bind:recovery={recovery.current}
    onSend={send}
    onResend={(provider) => resendCode(confirmation.resendUrl, provider)}
/>
<AuthLink href={confirmation.cancelUrl}>{t('actions.cancel')}</AuthLink>
