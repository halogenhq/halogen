<script module lang="ts">
    import { translator, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.password_reset.request.title'),
                description: t('auth.password_reset.request.description', {
                    login: t('auth.login.fields.email').toLowerCase(),
                }),
            },
        ];
    };
</script>

<script lang="ts">
    import { failed, withoutRequiredMarks, type AuthRequestPasswordResetProps } from '@halogenhq/core';
    import { AuthLink } from '@/components/auth-link';
    import ResetLinkSent from '@/components/auth/reset-link-sent.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { RenderHook } from '@/components/render-hook';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    let { form, url, loginUrl }: AuthRequestPasswordResetProps = $props();
    const t = useTranslator();
    const store = useFormStore(() => ({ components: withoutRequiredMarks(form.components), operation: 'create' }));
    const processing = useFormSelector(store, (form) => form.processing);
    let sentTo = $state<string>();

    function send(onSent?: () => void) {
        store.submit('post', url, {
            onSuccess: (page) => {
                if (failed(page)) return;
                sentTo = String(store.getSnapshot().values.email ?? '');
                onSent?.();
            },
        });
    }
    function submit(event: SubmitEvent) {
        event.preventDefault();
        send();
    }
</script>

{#if sentTo !== undefined}
    <ResetLinkSent {store} email={sentTo} {loginUrl} {send} onChangeAddress={() => (sentTo = undefined)} />
{:else}
    <RenderHook hook="requestPasswordResetFormBefore" />
    <form novalidate onsubmit={submit}>
        <FieldGroup>
            <FormRenderer {store} resourceUrl={url} columns={form.columns} />
            <SubmitButton pending={processing.current} class="w-full">
                {t('auth.password_reset.request.action')}
            </SubmitButton>
            <AuthLink href={loginUrl}>{t('auth.password_reset.request.back')}</AuthLink>
        </FieldGroup>
    </form>
    <RenderHook hook="requestPasswordResetFormAfter" />
{/if}
