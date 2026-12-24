<script lang="ts">
    import { withoutRequiredMarks, type AuthResetPasswordProps } from '@halogenhq/core';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { RenderHook } from '@/components/render-hook';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    let { form, url, token, email }: Pick<AuthResetPasswordProps, 'form' | 'url' | 'token' | 'email'> = $props();
    const t = useTranslator();
    const store = useFormStore(() => ({
        components: withoutRequiredMarks(form.components),
        operation: 'create',
        record: { email },
    }));
    const processing = useFormSelector(store, (form) => form.processing);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        store.submit('post', url, undefined, (values) => ({ ...values, token, email }));
    }
</script>

<RenderHook hook="resetPasswordFormBefore" />
<form novalidate onsubmit={submit}>
    <FieldGroup>
        <FormRenderer {store} resourceUrl={url} columns={form.columns} />
        <SubmitButton pending={processing.current} class="w-full">{t('auth.password_reset.reset.action')}</SubmitButton>
    </FieldGroup>
</form>
<RenderHook hook="resetPasswordFormAfter" />
