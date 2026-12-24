<script lang="ts">
    import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
    import { router } from '@inertiajs/svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // Sends the passkey's answer as the challenge's code.
    let { url, provider, options }: { url: string; provider: string; options: unknown } = $props();
    const t = useTranslator();
    let pending = $state(false);
    let error = $state<string>();
    const supported = $derived(isPasskeySupported() && !!options);

    async function confirm() {
        error = undefined;
        pending = true;
        const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
        if (!code) {
            error = t('auth.multi_factor.passkey.failed');
            pending = false;
            return;
        }
        router.post(
            url,
            { provider, code },
            {
                preserveState: true,
                onSuccess: () => router.flushAll(),
                onError: (errors) => (error = errors.code),
                onFinish: () => (pending = false),
            },
        );
    }
</script>

<FieldGroup>
    {#if supported}
        <SubmitButton {pending} class="w-full" onclick={() => void confirm()}>
            {t('auth.multi_factor.challenge.use_passkey')}
        </SubmitButton>
    {:else}
        <FieldDescription class="text-center">{t('auth.multi_factor.passkey.unsupported')}</FieldDescription>
    {/if}
    {#if error}<FieldError>{error}</FieldError>{/if}
</FieldGroup>
