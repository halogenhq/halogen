import { Form, usePage } from '@inertiajs/react';
import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';
import { SubmitButton } from '@/components/submit-button';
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
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';

/** The fields, whose ids differ from their names, since the profile above has its own `current_password`. */
const fields = ['current_password', 'password', 'password_confirmation'] as const;

/**
 * Changes the user's password, under the profile's form: it needs the current one, keeps this session and logs out
 * the user's others. The fields clear after each try, so that no password stays in the page. Each has a button that
 * shows what the user typed, unless the panel leaves it out (`Panel::without_revealable_passwords`).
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
            noValidate
        >
            {({ errors, processing }) => (
                <FieldSet>
                    <FieldLegend>{t('auth.profile.password.title')}</FieldLegend>
                    <FieldDescription>{t('auth.profile.password.description')}</FieldDescription>
                    <FieldGroup>
                        {fields.map((name) => (
                            <Field key={name} data-invalid={!!errors[name]}>
                                <FieldLabel htmlFor={`update-${name}`}>{labels[name]}</FieldLabel>
                                <PasswordInput
                                    revealable={!panel.withoutRevealablePasswords}
                                    id={`update-${name}`}
                                    name={name}
                                    autoComplete={name === 'current_password' ? 'current-password' : 'new-password'}
                                    required
                                    aria-invalid={!!errors[name]}
                                />
                                <FieldError>{errors[name]}</FieldError>
                            </Field>
                        ))}
                        <div className="flex gap-2">
                            <SubmitButton pending={processing}>{t('auth.profile.password.action')}</SubmitButton>
                        </div>
                    </FieldGroup>
                </FieldSet>
            )}
        </Form>
    );
}

type PasswordInputProps = Pick<ComponentProps<'input'>, 'id' | 'name' | 'autoComplete' | 'required' | 'aria-invalid'>;

/** A password input, with the button that shows and hides what the user typed when it is `revealable`. */
function PasswordInput({ revealable, ...props }: PasswordInputProps & { revealable: boolean }) {
    const t = useTranslator();
    const [revealed, setRevealed] = useState(false);
    if (!revealable) return <Input type="password" className={fieldSurface} {...props} />;
    return (
        <InputGroup className={fieldSurface}>
            <InputGroupInput type={revealed ? 'text' : 'password'} {...props} />
            <InputGroupAddon align="inline-end">
                <InputGroupButton
                    size="icon-xs"
                    aria-label={t(revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show')}
                    aria-controls={props.id}
                    aria-pressed={revealed}
                    onClick={() => setRevealed((shown) => !shown)}
                >
                    {revealed ? <EyeOffIcon /> : <EyeIcon />}
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    );
}
