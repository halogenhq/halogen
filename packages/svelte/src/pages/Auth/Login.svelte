<script module lang="ts">
    import { isBuiltin, translator, type Component, type SharedProps } from '@halogenhq/core';
    import { hasHint } from '@halogenhq/core/form-control';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    // The plain login form that the page draws before the bundle runs, which posts without it.
    const FRAME = 'form[data-halogen-login]';

    // The password's label line takes the link unless the host's form gives that line something else, or has no such
    // field.
    function hasRoomForLink(component: Component) {
        return (
            isBuiltin(component) &&
            component.component === 'TextInput' &&
            component.name === 'password' &&
            !component.hiddenLabel &&
            !component.inlineLabel &&
            !component.hintActions?.length &&
            !hasHint(component)
        );
    }

    export const layout = (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [AuthLayout, { title: t('auth.login.title') }];
    };
</script>

<script lang="ts">
    import { clearLoginError, frameDraft, withoutRequiredMarks, type AuthLoginProps } from '@halogenhq/core';
    import { isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
    import { Link, router } from '@inertiajs/svelte';
    import { onMount, untrack } from 'svelte';
    import { AUTH_LINK, AuthLink, ON_CARD, WRAPS } from '@/components/auth-link';
    import PasskeyLogin from '@/components/auth/passkey-login.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import Icon from '@/components/icon.svelte';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import { RenderHook } from '@/components/render-hook';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldGroup, FieldSeparator } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    // This form takes the plain form's place, with what the user typed there and the focus of the field they were in. A
    // button of the panel's social login is a plain link, since the redirect leaves the application.
    let {
        form,
        url,
        idleTimeout,
        requestPasswordResetUrl,
        registrationUrl,
        passkeyLoginUrl,
        socialProviders = [],
    }: AuthLoginProps = $props();
    const t = useTranslator();
    const panel = usePanel();
    const passkeyUrl = $derived(isPasskeySupported() ? passkeyLoginUrl : undefined);
    const hasButtons = $derived(!!passkeyUrl || socialProviders.length > 0);
    // The login field's autofill offers the user's passkeys too.
    const components = $derived.by(() => {
        const shown = withoutRequiredMarks(form?.components ?? []);
        if (!passkeyUrl) return shown;
        const { loginField } = panel.current;
        return shown.map((component) =>
            component.component === 'TextInput' && 'name' in component && component.name === loginField
                ? { ...component, autocomplete: 'username webauthn' }
                : component,
        );
    });
    const onLabel = $derived(!!form?.components.some(hasRoomForLink));
    const store = useFormStore(() => ({ components, operation: 'create' }));
    const processing = useFormSelector(store, (form) => form.processing);
    // Before the fields mount, whose autofocus would take the focus from the plain form's field.
    const active = typeof document === 'undefined' ? null : document.activeElement;
    const focused = active instanceof HTMLInputElement && active.closest(FRAME) ? active.name : undefined;

    onMount(() => {
        const plain = document.querySelector<HTMLFormElement>(FRAME);
        if (!plain) return;
        const { fields } = store.getSnapshot();
        for (const [name, value] of Object.entries(frameDraft(new FormData(plain), panel.current.loginField))) {
            if (fields.some((field) => field.name === name)) store.setValue(name, value);
        }
        plain.closest('[data-halogen-shell]')?.remove();
    });

    $effect(() => {
        const { loginField } = panel.current;
        return untrack(() => clearLoginError(store, loginField));
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        if (url) store.submit('post', url, { onSuccess: () => router.flushAll() });
    }
</script>

{#snippet forgot()}
    {#if requestPasswordResetUrl}
        <AuthLink href={requestPasswordResetUrl}>{t('auth.login.forgot_password')}</AuthLink>
    {/if}
{/snippet}

{#if idleTimeout}<Banner>{t('auth.login.idle', { count: Math.floor(idleTimeout / 60) })}</Banner>{/if}
<RenderHook hook="loginFormBefore" />
{#if form && url}
    <form novalidate onsubmit={submit}>
        <FieldGroup>
            <FormRenderer
                {store}
                resourceUrl={url}
                columns={form.columns}
                autofocus={focused}
                labelLinks={onLabel && requestPasswordResetUrl ? { password: forgot } : undefined}
            />
            <SubmitButton pending={processing.current} class="w-full">{t('auth.login.actions.login')}</SubmitButton>
            {#if !onLabel}{@render forgot()}{/if}
        </FieldGroup>
    </form>
{:else if !hasButtons}
    <FieldDescription>{t('auth.login.unavailable')}</FieldDescription>
{/if}
{#if hasButtons}
    {#if form}<FieldSeparator class={ON_CARD}>{t('auth.login.or')}</FieldSeparator>{/if}
    <div class="flex flex-col gap-2">
        {#if passkeyUrl}<PasskeyLogin url={passkeyUrl} {store} hasField={!!form} />{/if}
        {#each socialProviders as provider (provider.name)}
            <Button variant="outline" class={WRAPS}>
                {#snippet render({ props })}
                    <a {...props} href={provider.url}>
                        {#if provider.icon}<Icon name={provider.icon} />{/if}
                        {t('auth.login.continue_with', { provider: provider.label })}
                    </a>
                {/snippet}
            </Button>
        {/each}
    </div>
{/if}
{#if registrationUrl}
    <FieldDescription class="text-center nth-last-2:mt-0">
        {t('auth.login.no_account')}
        <Link href={registrationUrl} class={AUTH_LINK}>{t('auth.login.sign_up')}</Link>
    </FieldDescription>
{/if}
<RenderHook hook="loginFormAfter" />
