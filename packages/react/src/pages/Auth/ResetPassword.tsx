import { loginLabel, translator, type SharedData } from '@halogenhq/core';
import { Form, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = {
    /** The token of the link that opened the page. */
    token: string;
    /** The login of the account that the link resets, from the link. */
    login: string;
    /** Whether the link no longer works: it was used, replaced or is over an hour old. */
    isExpired: boolean;
};

/** Sets a new password through the link that the password reset emailed, or offers a new link for one that expired. */
export default function ResetPassword({ token, login, isExpired }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const field = panel.loginField;

    if (isExpired) {
        return (
            <Button className="w-full" render={<Link href={`${panel.path}/forgot-password`} />}>
                {t('auth.password_reset.expired.action')}
            </Button>
        );
    }

    return (
        <Form
            action={`${panel.path}/reset-password`}
            method="post"
            transform={(data) => ({ ...data, token, [field]: login })}
            resetOnError={['password', 'password_confirmation']}
        >
            {({ errors, processing }) => (
                <FieldGroup>
                    <Field data-invalid={!!errors[field]}>
                        <FieldLabel htmlFor={field}>{loginLabel(field, t)}</FieldLabel>
                        <Input
                            id={field}
                            type={field === 'email' ? 'email' : 'text'}
                            autoComplete="username"
                            value={login}
                            readOnly
                            aria-invalid={!!errors[field]}
                        />
                        <FieldError>{errors[field]}</FieldError>
                    </Field>
                    <Field data-invalid={!!errors.password}>
                        <FieldLabel htmlFor="password">{t('auth.password_reset.reset.fields.password')}</FieldLabel>
                        <Input
                            id="password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            autoFocus
                            required
                            aria-invalid={!!errors.password}
                        />
                        <FieldError>{errors.password}</FieldError>
                    </Field>
                    <Field data-invalid={!!errors.password_confirmation}>
                        <FieldLabel htmlFor="password_confirmation">
                            {t('auth.password_reset.reset.fields.password_confirmation')}
                        </FieldLabel>
                        <Input
                            id="password_confirmation"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            aria-invalid={!!errors.password_confirmation}
                        />
                        <FieldError>{errors.password_confirmation}</FieldError>
                    </Field>
                    <Button type="submit" disabled={processing} className="w-full">
                        {t('auth.password_reset.reset.action')}
                    </Button>
                </FieldGroup>
            )}
        </Form>
    );
}

ResetPassword.layout = (props: Props & SharedData): LayoutProps => {
    const t = translator(props);
    return props.isExpired
        ? { title: t('auth.password_reset.expired.title'), description: t('auth.password_reset.expired.description') }
        : { title: t('auth.password_reset.reset.title'), description: t('auth.password_reset.reset.description') };
};
