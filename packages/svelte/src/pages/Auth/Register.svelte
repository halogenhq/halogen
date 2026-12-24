<script module lang="ts">
    import { translator, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [AuthLayout, { title: t('auth.registration.title') }];
    };
</script>

<script lang="ts">
    import { withoutRequiredMarks, type AuthRegisterProps } from '@halogenhq/core';
    import { Link, router } from '@inertiajs/svelte';
    import { AUTH_LINK } from '@/components/auth-link';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    // A sign-up that goes through leads to the email verification prompt or to the panel.
    let { form, url, loginUrl }: AuthRegisterProps = $props();
    const t = useTranslator();
    const store = useFormStore(() => ({ components: withoutRequiredMarks(form.components), operation: 'create' }));
    const processing = useFormSelector(store, (form) => form.processing);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        store.submit('post', url, { onSuccess: () => router.flushAll() });
    }
</script>

<form novalidate onsubmit={submit}>
    <FieldGroup>
        <FormRenderer {store} resourceUrl={url} columns={form.columns} />
        <SubmitButton pending={processing.current} class="w-full">{t('auth.registration.action')}</SubmitButton>
    </FieldGroup>
</form>
<FieldDescription class="text-center nth-last-2:mt-0">
    {t('auth.registration.have_account')}
    <Link href={loginUrl} class={AUTH_LINK}>{t('auth.registration.log_in')}</Link>
</FieldDescription>
