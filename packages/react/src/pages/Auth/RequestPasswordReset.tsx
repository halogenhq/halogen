import {
    failed,
    translator,
    withoutRequiredMarks,
    type AuthRequestPasswordResetProps,
    type FormStore,
    type SharedProps,
} from '@halogenhq/core';
import { resetLayoutProps, setLayoutProps } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthRequestPasswordResetProps;

export default function RequestPasswordReset({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const components = useMemo(() => withoutRequiredMarks(form.components), [form.components]);
    const store = useFormStore({ components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);
    const [sentTo, setSentTo] = useState<string>();
    const send = (onSent?: () => void) =>
        store.submit('post', url, {
            onSuccess: (page) => {
                if (failed(page)) return;
                setSentTo(String(store.getSnapshot().values.email ?? ''));
                onSent?.();
            },
        });

    if (sentTo !== undefined) {
        return (
            <Sent
                store={store}
                email={sentTo}
                loginUrl={loginUrl}
                send={send}
                onChangeAddress={() => setSentTo(undefined)}
            />
        );
    }
    return (
        <>
            <RenderHook hook="requestPasswordResetFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    send();
                }}
            >
                <FieldGroup>
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} />
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.password_reset.request.action')}
                    </SubmitButton>
                    <AuthLink href={loginUrl}>{t('auth.password_reset.request.back')}</AuthLink>
                </FieldGroup>
            </form>
            <RenderHook hook="requestPasswordResetFormAfter" />
        </>
    );
}

type SentProps = {
    store: FormStore;
    email: string;
    loginUrl: string;
    send: (onSent: () => void) => void;
    onChangeAddress: () => void;
};

// The same words whether or not an account matches, so that the page doesn't tell who has one. The form's values go
// again as they are, and what the server refuses of them, such as a third request in a minute, shows here.
function Sent({ store, email, loginUrl, send, onChangeAddress }: SentProps) {
    const t = useTranslator();
    const processing = useFormSelector(store, (form) => form.processing);
    const error = useFormSelector(store, (form) => Object.values(form.errors)[0]);
    const [resent, setResent] = useState(false);
    const answer = useRef<HTMLParagraphElement>(null);
    // The form took the focus with it.
    useEffect(() => answer.current?.focus(), []);
    useEffect(() => {
        setLayoutProps({ title: t('auth.password_reset.sent.title'), description: undefined });
        return () => resetLayoutProps();
    }, [t]);

    return (
        <FieldGroup>
            <FieldDescription ref={answer} tabIndex={-1} className="wrap-anywhere outline-none">
                {t('auth.password_reset.sent.description', { email })}
            </FieldDescription>
            <div className="flex flex-col gap-2">
                <SubmitButton
                    type="button"
                    variant="outline"
                    pending={processing}
                    className="w-full"
                    onClick={() => {
                        setResent(false);
                        send(() => setResent(true));
                    }}
                >
                    {t('auth.password_reset.sent.resend')}
                </SubmitButton>
                <FieldError>{error}</FieldError>
                <FieldDescription role="status" className="empty:sr-only">
                    {resent && t('auth.password_reset.sent.resent')}
                </FieldDescription>
            </div>
            <AuthLinkButton onClick={onChangeAddress}>{t('auth.password_reset.sent.change')}</AuthLinkButton>
            <AuthLink href={loginUrl}>{t('auth.password_reset.request.back')}</AuthLink>
        </FieldGroup>
    );
}

RequestPasswordReset.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.password_reset.request.title'),
            description: t('auth.password_reset.request.description', {
                login: t('auth.login.fields.email').toLowerCase(),
            }),
        },
    ];
};
