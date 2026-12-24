<script lang="ts">
    import type { AppAuthenticationSecret } from '@halogenhq/core';
    import { Form } from '@inertiajs/svelte';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Button } from '@/components/patterns/button';
    import Spinner from '@/components/patterns/spinner.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';
    import CodeField from './code-field.svelte';
    import QrCode from './qr-code.svelte';
    import { useSetUp, VISIT } from './visit.svelte';

    // The new secret never enters the page's props.
    let { base, length, confirmUrl, onDone }: { base: string; length: number; confirmUrl: string; onDone: () => void } =
        $props();
    const t = useTranslator();
    const answer = useSetUp<AppAuthenticationSecret>(
        () => `${base}/app/create`,
        () => confirmUrl,
    );
    const secret = $derived(answer.data);
</script>

<DialogHeader>
    <DialogTitle>{t('auth.multi_factor.app.label')}</DialogTitle>
    <DialogDescription>{t('auth.multi_factor.app.set_up_description')}</DialogDescription>
</DialogHeader>
{#if answer.failed}
    <p role="alert" class="text-sm text-destructive">{t('auth.multi_factor.app.load_failed')}</p>
{:else if !secret}
    <div class="flex justify-center py-6" aria-busy="true"><Spinner class="text-muted-foreground" /></div>
{:else}
    <div class="flex flex-col items-center gap-4">
        <QrCode text={secret.url} label={t('auth.multi_factor.app.qr_code')} />
        <Field>
            <FieldLabel for="mfa-app-secret">{t('auth.multi_factor.app.secret')}</FieldLabel>
            <div class="flex gap-2">
                <Input id="mfa-app-secret" value={secret.secret} readonly class="font-mono" />
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={t('auth.multi_factor.recovery_codes.copy')}
                    onclick={() => void copyText(secret.secret, t)}
                >
                    <CopyIcon aria-hidden="true" />
                </Button>
            </div>
        </Field>
        <Form
            action={`${base}/app`}
            method="post"
            options={VISIT}
            resetOnError
            onSuccess={() => onDone()}
            class="w-full"
        >
            {#snippet children({ errors, processing })}
                <FieldGroup>
                    <CodeField {length} error={errors.code} disabled={processing} />
                    <SubmitButton pending={processing} class="w-full">{t('auth.multi_factor.enable')}</SubmitButton>
                </FieldGroup>
            {/snippet}
        </Form>
    </div>
{/if}
