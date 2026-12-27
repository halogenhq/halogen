<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import PasswordInput from '@/components/password-input.svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldError, FieldLabel } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The server takes the password with the request, since ending the other sessions hashes it again.
    let { url }: { url: string } = $props();
    const panel = usePanel();
    const t = useTranslator();
    let open = $state(false);
</script>

<Button variant="outline" onclick={() => (open = true)}>{t('auth.devices.action')}</Button>
<ResponsiveDialog bind:open>
    <ResponsiveDialogContent class="sm:max-w-sm!">
        <DialogHeader class="pe-8">
            <DialogTitle>{t('auth.devices.confirm.title')}</DialogTitle>
            <DialogDescription>{t('auth.devices.confirm.description')}</DialogDescription>
        </DialogHeader>
        <Form
            action={url}
            method="delete"
            options={{ preserveScroll: true }}
            resetOnError
            onSuccess={() => (open = false)}
            novalidate
            class="flex flex-col gap-4"
        >
            {#snippet children({ errors, processing })}
                <Field data-invalid={!!errors.password}>
                    <FieldLabel for="devices-password">
                        {t('auth.profile.password.fields.current_password')}
                    </FieldLabel>
                    <PasswordInput
                        revealable={!panel.current.withoutRevealablePasswords}
                        id="devices-password"
                        name="password"
                        autocomplete="current-password"
                        required
                        aria-invalid={!!errors.password}
                    />
                    {#if errors.password}<FieldError>{errors.password}</FieldError>{/if}
                </Field>
                <DialogFooter>
                    <Button type="button" variant="outline" onclick={() => (open = false)}>
                        {t('actions.cancel')}
                    </Button>
                    <SubmitButton pending={processing}>{t('auth.devices.action')}</SubmitButton>
                </DialogFooter>
            {/snippet}
        </Form>
    </ResponsiveDialogContent>
</ResponsiveDialog>
