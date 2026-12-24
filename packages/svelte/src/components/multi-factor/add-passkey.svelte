<script lang="ts">
    import { isBlankText } from '@halogenhq/core';
    import { createPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
    import { router } from '@inertiajs/svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';
    import { useSetUp, VISIT } from './visit.svelte';

    // Registers the credential that the browser's ceremony answers. An answer ends its ceremony, so a refused one starts
    // another.
    let { base, confirmUrl, onDone }: { base: string; confirmUrl: string; onDone: () => void } = $props();
    const t = useTranslator();
    let name = $state('');
    let pending = $state(false);
    let errors = $state.raw<Record<string, string>>({});
    const supported = isPasskeySupported();
    const options = useSetUp<Parameters<typeof createPasskey>[0]>(
        () => (supported ? `${base}/passkeys/create` : null),
        () => confirmUrl,
    );
    const invalid = $derived(errors.name ?? errors.credential);

    async function add(event: SubmitEvent) {
        event.preventDefault();
        if (!options.data) return;
        errors = {};
        pending = true;
        const credential = await createPasskey(options.data).catch(() => null);
        if (!credential) {
            errors = { credential: t('auth.multi_factor.passkey.failed') };
            pending = false;
            return;
        }
        router.post(
            `${base}/passkeys`,
            { name, credential },
            {
                ...VISIT,
                onSuccess: () => onDone(),
                onError: (refused) => {
                    errors = refused;
                    options.reload();
                },
                onFinish: () => (pending = false),
            },
        );
    }
</script>

<DialogHeader>
    <DialogTitle>{t('auth.multi_factor.passkey.add')}</DialogTitle>
    <DialogDescription>
        {t(supported ? 'auth.multi_factor.passkey.description' : 'auth.multi_factor.passkey.unsupported')}
    </DialogDescription>
</DialogHeader>
{#if supported}
    <form novalidate onsubmit={add}>
        <FieldGroup>
            <Field data-invalid={!!invalid}>
                <FieldLabel for="mfa-passkey-name">{t('auth.multi_factor.passkey.name')}</FieldLabel>
                <Input
                    id="mfa-passkey-name"
                    bind:value={name}
                    name="name"
                    maxlength={255}
                    required
                    aria-invalid={!!errors.name}
                />
                {#if invalid}<FieldError>{invalid}</FieldError>{/if}
            </Field>
            {#if options.failed}
                <p role="alert" class="text-sm text-destructive">{t('auth.multi_factor.passkey.load_failed')}</p>
            {/if}
            <SubmitButton {pending} disabled={!options.data || isBlankText(name)} class="w-full">
                {t('auth.multi_factor.passkey.add')}
            </SubmitButton>
        </FieldGroup>
    </form>
{/if}
