<script module lang="ts">
    // Under the panel's path.
    const BASE = 'multi-factor-authentication';
</script>

<script lang="ts">
    import type { MultiFactorAuthenticationState } from '@halogenhq/core';
    import { needsFactor } from '@halogenhq/core/multi-factor-authentication';
    import { sectionId } from '@/components/fields/section.svelte';
    import AppAuthentication from '@/components/multi-factor/app-authentication.svelte';
    import EmailAuthentication from '@/components/multi-factor/email-authentication.svelte';
    import HostedProvider from '@/components/multi-factor/hosted-provider.svelte';
    import Passkeys from '@/components/multi-factor/passkeys.svelte';
    import { Section, type SectionVariant } from '@/components/patterns/section';
    import RecoveryCodesDialog from '@/components/recovery-codes-dialog.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // Every change leads a user who hasn't confirmed it's them recently to the confirm page first, which returns here. A
    // code only proves that an app or a mailbox works, as it's turned on. The set-up page draws it `flat`, inside its own
    // card, whose heading says the same as the section's.
    let {
        state: factors,
        variant,
        aside,
    }: {
        state: MultiFactorAuthenticationState;
        variant?: SectionVariant;
        // Beside its heading, as the profile's sections are.
        aside?: boolean;
    } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const base = $derived(`${panel.current.path}/${BASE}`);
    const title = $derived(t('auth.multi_factor.title'));
    const description = $derived(
        t(needsFactor(factors) ? 'auth.multi_factor.required_description' : 'auth.multi_factor.description'),
    );
</script>

<Section
    id={sectionId(title)}
    {variant}
    {aside}
    title={variant === 'flat' ? undefined : title}
    description={variant === 'flat' ? undefined : description}
>
    <div class="-mx-(--card-spacing) flex flex-col divide-y">
        {#if factors.app}<AppAuthentication {base} app={factors.app} confirmUrl={factors.confirmUrl} />{/if}
        {#if factors.email}<EmailAuthentication {base} email={factors.email} />{/if}
        {#if factors.passkeys}
            <Passkeys {base} passkeys={factors.passkeys} confirmUrl={factors.confirmUrl} />
        {/if}
        {#each factors.providers ?? [] as provider (provider.id)}<HostedProvider {base} {provider} />{/each}
    </div>
    <RecoveryCodesDialog />
</Section>
