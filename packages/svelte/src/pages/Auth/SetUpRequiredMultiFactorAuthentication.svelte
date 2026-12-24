<script module lang="ts">
    import { translator, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.multi_factor.set_up.title'),
                description: t('auth.multi_factor.set_up.description'),
            },
        ];
    };
</script>

<script lang="ts">
    import type { AuthSetUpRequiredMultiFactorAuthenticationProps } from '@halogenhq/core';
    import { Link } from '@inertiajs/svelte';
    import LogOutButton from '@/components/auth/log-out-button.svelte';
    import MultiFactorAuthentication from '@/components/multi-factor-authentication.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // A user whom the panel requires a second factor of sees this until they turn one on.
    let { multiFactorAuthentication, continueUrl }: AuthSetUpRequiredMultiFactorAuthenticationProps = $props();
    const t = useTranslator();
</script>

<MultiFactorAuthentication state={multiFactorAuthentication} variant="flat" />
{#if continueUrl}
    <Button class="w-full">
        {#snippet render({ props })}
            <Link {...props} href={continueUrl}>{t('auth.multi_factor.set_up.continue')}</Link>
        {/snippet}
    </Button>
{:else}
    <LogOutButton />
{/if}
