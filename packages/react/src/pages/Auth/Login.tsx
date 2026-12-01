import { Form, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import AuthLayout from '@/layouts/auth-layout';

export default function Login() {
    const { panel } = usePage().props;
    const login = panel.loginField;
    const label = login === 'email' ? 'Email address' : login.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());

    return (
        <AuthLayout
            title="Log in to your account"
            description={`Enter your ${label.toLowerCase()} and password below to log in`}
        >
            <Form
                action={`${panel.path}/login`}
                method="post"
                resetOnError={['password']}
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
                            <FieldLabel htmlFor="password">Password</FieldLabel>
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
                                Remember me
                            </FieldLabel>
                        </Field>
                        <Button type="submit" disabled={processing} className="w-full">
                            Log in
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AuthLayout>
    );
}
