import { Form, router, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { translator, useTranslator, type Translator } from '@/lib/i18n';
import type { LayoutProps, SharedData } from '@/types';

/** The label of the login field: Halogen's for `email`, or else the column's name, such as "Username". */
function loginLabel(login: string, t: Translator) {
    return login === 'email'
        ? t('auth.login.fields.email')
        : login.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());
}

export default function Login() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const login = panel.loginField;
    const label = loginLabel(login, t);

    return (
        <Form
            action={`${panel.path}/login`}
            method="post"
            resetOnError={['password']}
            onSuccess={() => router.flushAll()}
            transform={(data) => ({ ...data, remember: data.remember === 'on' })}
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
                        <FieldLabel htmlFor="password">{t('auth.login.fields.password')}</FieldLabel>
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
                    <Button type="submit" disabled={processing} className="w-full">
                        {t('auth.login.actions.login')}
                    </Button>
                </FieldGroup>
            )}
        </Form>
    );
}

Login.layout = (props: SharedData): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.login.title'),
        description: t('auth.login.description', { login: loginLabel(props.panel.loginField, t).toLowerCase() }),
    };
};
