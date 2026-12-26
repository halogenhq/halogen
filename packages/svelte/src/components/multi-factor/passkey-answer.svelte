<script lang="ts">
    import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // The passkey's answer is the challenge's code.
    let {
        options,
        error,
        processing,
        onAnswer,
    }: { options: unknown; error?: string; processing: boolean; onAnswer: (code: string) => void } = $props();
    const t = useTranslator();
    let signing = $state(false);
    let failed = $state(false);
    const supported = $derived(isPasskeySupported() && !!options);
    const shown = $derived(failed ? t('auth.multi_factor.passkey.failed') : signing ? undefined : error);

    async function sign() {
        failed = false;
        signing = true;
        const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
        signing = false;
        if (code) onAnswer(code);
        else failed = true;
    }
</script>

<FieldGroup>
    {#if supported}
        <SubmitButton type="button" pending={signing || processing} class="w-full" onclick={() => void sign()}>
            {t('auth.multi_factor.challenge.use_passkey')}
        </SubmitButton>
    {:else}
        <FieldDescription class="text-center">{t('auth.multi_factor.passkey.unsupported')}</FieldDescription>
    {/if}
    {#if shown}<FieldError>{shown}</FieldError>{/if}
</FieldGroup>
