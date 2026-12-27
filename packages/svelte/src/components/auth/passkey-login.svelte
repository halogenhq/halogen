<script lang="ts">
    import { requestJson, type FormStore } from '@halogenhq/core';
    import { getPasskey, isConditionalMediationAvailable } from '@halogenhq/core/multi-factor-authentication';
    import { router } from '@inertiajs/svelte';
    import FingerprintIcon from '@lucide/svelte/icons/fingerprint';
    import { untrack } from 'svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldError } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // Each login is a ceremony of its own, whose options the server answers once. The login field's autofill waits for a
    // passkey from the page's start, and a click on the button stops it for a ceremony of the button's own; a failed or
    // cancelled one starts the autofill's again.
    let { url, store, hasField }: { url: string; store: FormStore; hasField: boolean } = $props();
    const t = useTranslator();
    let pending = $state(false);
    let error = $state<string>();
    let round = $state(0);
    let waiting: AbortController | undefined;

    async function ceremony(signal: AbortSignal, mediation?: CredentialMediationRequirement) {
        // Core's request rather than the panel's JSON helper, whose chunk the login page loads none of.
        const options = await requestJson<{ publicKey: PublicKeyCredentialRequestOptionsJSON }>({
            method: 'get',
            url,
            signal,
        }).catch(() => null);
        return options && getPasskey(options, { mediation, signal });
    }

    function submit(credential: string) {
        pending = true;
        router.post(
            url,
            { credential, remember: store.getSnapshot().values.remember === true },
            {
                preserveState: true,
                onSuccess: () => router.flushAll(),
                onError: (errors) => {
                    error = errors.credential;
                    round += 1;
                },
                onFinish: () => (pending = false),
            },
        );
    }

    async function autofill(signal: AbortSignal) {
        if (!hasField || !(await isConditionalMediationAvailable())) return;
        const credential = await ceremony(signal, 'conditional');
        if (credential && !signal.aborted) submit(credential);
    }

    $effect(() => {
        void round;
        const controller = new AbortController();
        waiting = controller;
        untrack(() => void autofill(controller.signal));
        return () => controller.abort();
    });

    async function confirm() {
        waiting?.abort();
        const controller = new AbortController();
        waiting = controller;
        error = undefined;
        pending = true;
        const credential = await ceremony(controller.signal);
        if (credential) return submit(credential);
        pending = false;
        error = t('auth.multi_factor.passkey.failed');
        round += 1;
    }
</script>

<SubmitButton variant="outline" {pending} class="w-full" onclick={() => void confirm()}>
    <FingerprintIcon aria-hidden="true" />
    {t('auth.login.passkey.action')}
</SubmitButton>
{#if error}<FieldError>{error}</FieldError>{/if}
