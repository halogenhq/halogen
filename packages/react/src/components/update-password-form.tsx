import { Form } from '@inertiajs/react';
import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';
import { sectionId } from '@/components/fields/section';
import { Section } from '@/components/patterns/section';
import { SubmitButton } from '@/components/submit-button';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The fields' ids differ from their names, since the profile above has its own `current_password`.
const fields = ['current_password', 'password', 'password_confirmation'] as const;

// Alone on its row, as wide as the two under it.
const FIRST = '@md:col-span-2 @md:max-w-[calc(50%-0.5rem)]';

// The fields clear after each try, so that no password stays in the page.
export function UpdatePasswordForm() {
    const panel = usePanel();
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
            noValidate
        >
            {({ errors, processing }) => (
                <Section
                    id={sectionId(t('auth.profile.password.title'))}
                    aside
                    title={t('auth.profile.password.title')}
                    description={t('auth.profile.password.description')}
                    footer={
                        <SubmitButton variant="outline" pending={processing}>
                            {t('auth.profile.password.action')}
                        </SubmitButton>
                    }
                >
                    <FieldGroup className="grid gap-x-4 @md:grid-cols-2">
                        {fields.map((name) => (
                            <Field
                                key={name}
                                data-invalid={!!errors[name]}
                                className={cn(name === 'current_password' && FIRST)}
                            >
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
                    </FieldGroup>
                </Section>
            )}
        </Form>
    );
}

type PasswordInputProps = Pick<ComponentProps<'input'>, 'id' | 'name' | 'autoComplete' | 'required' | 'aria-invalid'>;

function PasswordInput({ revealable, ...props }: PasswordInputProps & { revealable: boolean }) {
    const t = useTranslator();
    const [revealed, setRevealed] = useState(false);
    if (!revealable) return <Input type="password" {...props} />;
    return (
        <InputGroup>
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
