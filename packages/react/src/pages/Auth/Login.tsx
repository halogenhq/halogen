import { frameDraft, loginLabel, translator, type SharedProps, type AuthLoginProps } from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { useEffectEvent, useLayoutEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { AUTH_LINK, AuthLink } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup, FieldSeparator } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthLoginProps;

// The plain login form that the page draws before the bundle runs, which posts without it.
const FRAME = 'form[data-halogen-login]';

// This form takes the plain form's place, with what the user typed there and the focus of the field they were in. A
// button of the panel's social login is a plain link, since the redirect leaves the application.
export default function Login({ form, url, requestPasswordResetUrl, registrationUrl, socialProviders = [] }: Props) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const store = useFormStore({ components: form.components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);
    const [frame, setFrame] = useState<{ focused?: string }>();

    // As this form commits, so that nothing typed while it renders is lost: the browser hands over no key before the
    // render that the new state starts from a layout effect is done.
    const takeFrame = useEffectEvent(() => {
        const plain = document.querySelector<HTMLFormElement>(FRAME);
        if (!plain) return;
        const active = document.activeElement;
        setFrame({ focused: active instanceof HTMLInputElement && plain.contains(active) ? active.name : undefined });
        const { fields } = store.getSnapshot();
        for (const [name, value] of Object.entries(frameDraft(new FormData(plain), panel.loginField))) {
            if (fields.some((field) => field.name === name)) store.setValue(name, value);
        }
        plain.closest('[data-halogen-shell]')?.remove();
    });
    useLayoutEffect(() => takeFrame(), []);

    return (
        <>
            <RenderHook hook="loginFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    store.submit('post', url, { onSuccess: () => router.flushAll() });
                }}
            >
                <FieldGroup>
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} autofocus={frame?.focused} />
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.login.actions.login')}
                    </SubmitButton>
                    {requestPasswordResetUrl && (
                        <AuthLink href={requestPasswordResetUrl}>{t('auth.login.forgot_password')}</AuthLink>
                    )}
                </FieldGroup>
            </form>
            {socialProviders.length > 0 && (
                <div className="flex flex-col gap-2">
                    <FieldSeparator>{t('auth.login.or')}</FieldSeparator>
                    {socialProviders.map((provider) => (
                        <Button
                            key={provider.name}
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            render={<a href={provider.url} />}
                        >
                            {provider.icon && <Icon name={provider.icon} />}
                            {t('auth.login.continue_with', { provider: provider.label })}
                        </Button>
                    ))}
                </div>
            )}
            {registrationUrl && (
                <p className="text-center text-sm text-muted-foreground">
                    {t('auth.login.no_account')}{' '}
                    <Link href={registrationUrl} className={AUTH_LINK}>
                        {t('auth.login.sign_up')}
                    </Link>
                </p>
            )}
            <RenderHook hook="loginFormAfter" />
        </>
    );
}

Login.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.login.title'),
            description: t('auth.login.description', { login: loginLabel(props.panel.loginField, t).toLowerCase() }),
        },
    ];
};
