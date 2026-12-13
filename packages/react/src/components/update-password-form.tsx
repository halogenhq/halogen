import { Form, usePage } from '@inertiajs/react';
import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useId, useState, type ComponentProps } from 'react';
import { Section } from '@/components/patterns/section';
import { SubmitButton } from '@/components/submit-button';
import { Field, FieldError, FieldGroup, FieldLabel, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';

// The fields' ids differ from their names, since the profile above has its own `current_password`.
const fields = ['current_password', 'password', 'password_confirmation'] as const;

// The fields clear after each try, so that no password stays in the page.
export function UpdatePasswordForm() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const id = useId();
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
            noValidate
        >
            {({ errors, processing }) => (
                <Section
                    title={<span id={id}>{t('auth.profile.password.title')}</span>}
                    description={t('auth.profile.password.description')}
                >
                    <FieldSet aria-labelledby={id}>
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
                </Section>
            )}
        </Form>
    );
}

type PasswordInputProps = Pick<ComponentProps<'input'>, 'id' | 'name' | 'autoComplete' | 'required' | 'aria-invalid'>;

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
