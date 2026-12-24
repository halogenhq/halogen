<script module lang="ts">
    import { translator, type AuthEmailVerificationPromptProps, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: AuthEmailVerificationPromptProps & SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.email_verification.title'),
                description: t('auth.email_verification.description', { email: props.email }),
            },
        ];
    };
</script>

<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import LogOutButton from '@/components/auth/log-out-button.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // A user whose email isn't verified sees this instead of the panel.
    const panel = usePanel();
    const t = useTranslator();
</script>

<Form action={`${panel.current.path}/verify-email`} method="post">
    {#snippet children({ processing })}
        <SubmitButton pending={processing} class="w-full">{t('auth.email_verification.resend')}</SubmitButton>
    {/snippet}
</Form>
<LogOutButton />
