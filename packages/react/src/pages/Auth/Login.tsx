import {
    clearLoginError,
    frameDraft,
    isBuiltin,
    requestJson,
    translator,
    withoutRequiredMarks,
    type AuthLoginProps,
    type Component,
    type FormStore,
    type SharedProps,
} from '@halogenhq/core';
import { hasHint } from '@halogenhq/core/form-control';
import {
    getPasskey,
    isConditionalMediationAvailable,
    isPasskeySupported,
} from '@halogenhq/core/multi-factor-authentication';
import { Link, router, usePage } from '@inertiajs/react';
import { FingerprintIcon } from 'lucide-react';
import { useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { AUTH_LINK, AuthLink, ON_CARD, WRAPS } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/patterns/button';
import { FieldDescription, FieldError, FieldGroup, FieldSeparator } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthLoginProps;

// The plain login form that the page draws before the bundle runs, which posts without it.
const FRAME = 'form[data-halogen-login]';

// This form takes the plain form's place, with what the user typed there and the focus of the field they were in. A
// button of the panel's social login is a plain link, since the redirect leaves the application.
export default function Login({
    form,
    url,
    idleTimeout,
    requestPasswordResetUrl,
    registrationUrl,
    passkeyLoginUrl,
    socialProviders = [],
}: Props) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const passkeys = !!passkeyLoginUrl && isPasskeySupported();
    const hasButtons = passkeys || socialProviders.length > 0;
    // The login field's autofill offers the user's passkeys too.
    const components = useMemo(() => {
        const shown = withoutRequiredMarks(form?.components ?? []);
        return passkeys
            ? shown.map((component) =>
                  component.component === 'TextInput' && 'name' in component && component.name === panel.loginField
                      ? { ...component, autocomplete: 'username webauthn' }
                      : component,
              )
            : shown;
    }, [passkeys, form?.components, panel.loginField]);
    const forgot = useMemo(
        () =>
            requestPasswordResetUrl ? (
                <AuthLink href={requestPasswordResetUrl}>{t('auth.login.forgot_password')}</AuthLink>
            ) : null,
        [requestPasswordResetUrl, t],
    );
    const onLabel = !!form?.components.some(hasRoomForLink);
    const labelLinks = useMemo(() => (onLabel && forgot ? { password: forgot } : undefined), [onLabel, forgot]);
    const store = useFormStore({ components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);
    const [frame, setFrame] = useState<{ focused?: string }>();

    // As this form commits, so that nothing typed while it renders is lost: the browser hands over no key before the
    // render that the new state starts from a layout effect is done.
    const takeFrame = useEffectEvent(() => {
        const plain = document.querySelector<HTMLFormElement>(FRAME);
        if (!plain) return;
        const active = document.activeElement;
        setFrame({ focused: active instanceof HTMLInputElement && plain.contains(active) ? active.name : undefined });
        const { fields } = store.getSnapshot();
        for (const [name, value] of Object.entries(frameDraft(new FormData(plain), panel.loginField))) {
            if (fields.some((field) => field.name === name)) store.setValue(name, value);
        }
        plain.closest('[data-halogen-shell]')?.remove();
    });
    useLayoutEffect(() => takeFrame(), []);
    useEffect(() => clearLoginError(store, panel.loginField), [store, panel.loginField]);

    return (
        <>
            {idleTimeout && <Banner>{t('auth.login.idle', { count: Math.floor(idleTimeout / 60) })}</Banner>}
            <RenderHook hook="loginFormBefore" />
            {form && url && (
                <form
                    noValidate
                    onSubmit={(event) => {
                        event.preventDefault();
                        store.submit('post', url, { onSuccess: () => router.flushAll() });
                    }}
                >
                    <FieldGroup>
                        <FormRenderer
                            store={store}
                            resourceUrl={url}
                            columns={form.columns}
                            autofocus={frame?.focused}
                            labelLinks={labelLinks}
                        />
                        <SubmitButton pending={processing} className="w-full">
                            {t('auth.login.actions.login')}
                        </SubmitButton>
                        {!onLabel && forgot}
                    </FieldGroup>
                </form>
            )}
            {!form && !hasButtons && <FieldDescription>{t('auth.login.unavailable')}</FieldDescription>}
            {hasButtons && (
                <>
                    {form && <FieldSeparator className={ON_CARD}>{t('auth.login.or')}</FieldSeparator>}
                    <div className="flex flex-col gap-2">
                        {passkeys && passkeyLoginUrl && (
                            <PasskeyLogin url={passkeyLoginUrl} store={store} hasField={!!form} />
                        )}
                        {socialProviders.map((provider) => (
                            <Button
                                key={provider.name}
                                variant="outline"
                                className={WRAPS}
                                render={<a href={provider.url} />}
                            >
                                {provider.icon && <Icon name={provider.icon} />}
                                {t('auth.login.continue_with', { provider: provider.label })}
                            </Button>
                        ))}
                    </div>
                </>
            )}
            {registrationUrl && (
                <FieldDescription className="text-center nth-last-2:mt-0">
                    {t('auth.login.no_account')}{' '}
                    <Link href={registrationUrl} className={AUTH_LINK}>
                        {t('auth.login.sign_up')}
                    </Link>
                </FieldDescription>
            )}
            <RenderHook hook="loginFormAfter" />
        </>
    );
}

// The password's label line takes the link unless the host's form gives that line something else, or has no such field.
function hasRoomForLink(component: Component) {
    return (
        isBuiltin(component) &&
        component.component === 'TextInput' &&
        component.name === 'password' &&
        !component.hiddenLabel &&
        !component.inlineLabel &&
        !component.hintActions?.length &&
        !hasHint(component)
    );
}

type Options = { publicKey: PublicKeyCredentialRequestOptionsJSON };

// Each login is a ceremony of its own, whose options the server answers once. The login field's autofill waits for
// a passkey from the page's start, and a click on the button stops it for a ceremony of the button's own; a failed or
// cancelled one starts the autofill's again.
function PasskeyLogin({ url, store, hasField }: { url: string; store: FormStore; hasField: boolean }) {
    const t = useTranslator();
    const [pending, setPending] = useState(false);
    const [error, setError] = useState<string>();
    const [round, setRound] = useState(0);
    const waiting = useRef<AbortController>(null);

    const ceremony = async (signal: AbortSignal, mediation?: CredentialMediationRequirement) => {
        // Core's request rather than the panel's JSON helper, whose chunk the login page loads none of.
        const options = await requestJson<Options>({ method: 'get', url, signal }).catch(() => null);
        return options && getPasskey(options, { mediation, signal });
    };
    const submit = (credential: string) => {
        setPending(true);
        router.post(
            url,
            { credential, remember: store.getSnapshot().values.remember === true },
            {
                preserveState: true,
                onSuccess: () => router.flushAll(),
                onError: (errors) => {
                    setError(errors.credential);
                    setRound((round) => round + 1);
                },
                onFinish: () => setPending(false),
            },
        );
    };

    const autofill = useEffectEvent(async (signal: AbortSignal) => {
        if (!hasField || !(await isConditionalMediationAvailable())) return;
        const credential = await ceremony(signal, 'conditional');
        if (credential && !signal.aborted) submit(credential);
    });
    useEffect(() => {
        const controller = new AbortController();
        waiting.current = controller;
        void autofill(controller.signal);
        return () => controller.abort();
    }, [round]);

    const confirm = async () => {
        waiting.current?.abort();
        const controller = new AbortController();
        waiting.current = controller;
        setError(undefined);
        setPending(true);
        const credential = await ceremony(controller.signal);
        if (credential) return submit(credential);
        setPending(false);
        setError(t('auth.multi_factor.passkey.failed'));
        setRound((round) => round + 1);
    };

    return (
        <>
            <SubmitButton variant="outline" pending={pending} className="w-full" onClick={() => void confirm()}>
                <FingerprintIcon aria-hidden="true" />
                {t('auth.login.passkey.action')}
            </SubmitButton>
            <FieldError>{error}</FieldError>
        </>
    );
}

Login.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [AuthLayout, { title: t('auth.login.title') }];
};
