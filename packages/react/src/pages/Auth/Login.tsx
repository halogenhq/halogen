import { loginLabel, translator, type SharedProps, type AuthLoginProps } from '@halogenhq/core';
import { Form, Link, router, usePage } from '@inertiajs/react';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthLoginProps;

export default function Login({ canResetPassword }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const login = panel.loginField;
    const label = loginLabel(login, t);

    return (
        <>
            <RenderHook hook="loginFormBefore" />
            <Form
                action={`${panel.path}/login`}
                method="post"
                resetOnError={['password']}
                onSuccess={() => router.flushAll()}
                transform={(data) => ({ ...data, remember: data.remember === 'on' })}
                noValidate
            >
                {({ errors, processing }) => (
                    <FieldGroup>
                        <Field data-invalid={!!errors[login]}>
                            <FieldLabel htmlFor={login}>{label}</FieldLabel>
                            <Input
                                id={login}
                                name={login}
                                type={login === 'email' ? 'email' : 'text'}
                                autoComplete="username"
                                autoFocus
                                required
                                aria-invalid={!!errors[login]}
                            />
                            <FieldError>{errors[login]}</FieldError>
                        </Field>
                        <Field data-invalid={!!errors.password}>
                            <div className="flex items-center justify-between gap-2">
                                <FieldLabel htmlFor="password">{t('auth.login.fields.password')}</FieldLabel>
                                {canResetPassword && (
                                    <Link
                                        href={`${panel.path}/forgot-password`}
                                        className="text-sm underline-offset-4 hover:underline"
                                    >
                                        {t('auth.login.forgot_password')}
                                    </Link>
                                )}
                            </div>
                            <Input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                aria-invalid={!!errors.password}
                            />
                            <FieldError>{errors.password}</FieldError>
                        </Field>
                        <Field orientation="horizontal">
                            <Checkbox id="remember" name="remember" />
                            <FieldLabel htmlFor="remember" className="font-normal">
                                {t('auth.login.fields.remember')}
                            </FieldLabel>
                        </Field>
                        <SubmitButton pending={processing} className="w-full">
                            {t('auth.login.actions.login')}
                        </SubmitButton>
                    </FieldGroup>
                )}
            </Form>
            <RenderHook hook="loginFormAfter" />
        </>
    );
}

Login.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.login.title'),
        description: t('auth.login.description', { login: loginLabel(props.panel.loginField, t).toLowerCase() }),
    };
};
