import { loginLabel, translator, type SharedProps } from '@halogenhq/core';
import { Form, Link, usePage } from '@inertiajs/react';
import { SubmitButton } from '@/components/submit-button';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

/**
 * Asks for a link to reset a forgotten password. The answer is the same toast whether or not an account matches, so
 * that the page doesn't tell who has one.
 */
export default function RequestPasswordReset() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const login = panel.loginField;

    return (
        <Form action={`${panel.path}/forgot-password`} method="post" noValidate>
            {({ errors, processing }) => (
                <FieldGroup>
                    <Field data-invalid={!!errors[login]}>
                        <FieldLabel htmlFor={login}>{loginLabel(login, t)}</FieldLabel>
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
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.password_reset.request.action')}
                    </SubmitButton>
                    <Link
                        href={`${panel.path}/login`}
                        className="text-center text-sm underline-offset-4 hover:underline"
                    >
                        {t('auth.password_reset.request.back')}
                    </Link>
                </FieldGroup>
            )}
        </Form>
    );
}

RequestPasswordReset.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.password_reset.request.title'),
        description: t('auth.password_reset.request.description', {
            login: loginLabel(props.panel.loginField, t).toLowerCase(),
        }),
    };
};
