<script module lang="ts">
    import { translator, type AuthResetPasswordProps, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: AuthResetPasswordProps & SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            props.isExpired
                ? {
                      title: t('auth.password_reset.expired.title'),
                      description: t('auth.password_reset.expired.description'),
                  }
                : { title: t('auth.password_reset.reset.title') },
        ];
    };
</script>

<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import NewPassword from '@/components/auth/new-password.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // The emailed link gives the address, which shows read-only. A link that expired offers a new one instead.
    let { form, url, token, email, isExpired, requestPasswordResetUrl }: AuthResetPasswordProps = $props();
    const t = useTranslator();
</script>

{#if isExpired}
    <Button class="w-full">
        {#snippet render({ props })}
            <Link {...props} href={requestPasswordResetUrl}>{t('auth.password_reset.expired.action')}</Link>
        {/snippet}
    </Button>
{:else}
    <NewPassword {form} {url} {token} {email} />
{/if}
