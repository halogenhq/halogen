import { Form, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

/** The fields, whose ids differ from their names, since the profile above has its own `current_password`. */
const fields = ['current_password', 'password', 'password_confirmation'] as const;

/**
 * Changes the user's password, under the profile's form: it needs the current one, keeps this session and logs out
 * the user's others. The fields clear after each try, so that no password stays in the page.
 */
export function UpdatePasswordForm() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const labels = {
        current_password: t('auth.profile.password.fields.current_password'),
        password: t('auth.profile.password.fields.password'),
        password_confirmation: t('auth.profile.password.fields.password_confirmation'),
    };

    return (
        <Form
            action={`${panel.path}/password`}
            method="put"
            options={{ preserveScroll: true }}
            resetOnSuccess
            resetOnError={[...fields]}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            {({ errors, processing }) => (
                <FieldSet>
                    <FieldLegend>{t('auth.profile.password.title')}</FieldLegend>
                    <FieldDescription>{t('auth.profile.password.description')}</FieldDescription>
                    <FieldGroup>
                        {fields.map((name) => (
                            <Field key={name} data-invalid={!!errors[name]}>
                                <FieldLabel htmlFor={`update-${name}`}>{labels[name]}</FieldLabel>
                                <Input
                                    id={`update-${name}`}
                                    name={name}
                                    type="password"
                                    autoComplete={name === 'current_password' ? 'current-password' : 'new-password'}
                                    required
                                    aria-invalid={!!errors[name]}
                                />
                                <FieldError>{errors[name]}</FieldError>
                            </Field>
                        ))}
                        <div className="flex gap-2">
                            <Button type="submit" disabled={processing}>
                                {t('auth.profile.password.action')}
                            </Button>
                        </div>
                    </FieldGroup>
                </FieldSet>
            )}
        </Form>
    );
}
