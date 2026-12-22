import type { MultiFactorAuthenticationProviderState, MultiFactorAuthenticationState } from '@halogenhq/core';
import { ShieldCheckIcon } from 'lucide-react';
import { useRef } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { controlSurface } from '@/components/fields/control-state';
import { sectionId } from '@/components/fields/section';
import { Icon } from '@/components/icon';
import { AppAuthentication } from '@/components/multi-factor/app-authentication';
import { EmailAuthentication } from '@/components/multi-factor/email-authentication';
import { Factor } from '@/components/multi-factor/factor';
import { Passkeys } from '@/components/multi-factor/passkeys';
import { Section, type SectionVariant } from '@/components/patterns/section';
import { RecoveryCodesDialog } from '@/components/recovery-codes-dialog';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// Under the panel's path.
const BASE = 'multi-factor-authentication';

// Every change leads a user who hasn't confirmed it's them recently to the confirm page first, which returns here. A code
// only proves that an app or a mailbox works, as it's turned on. The set-up page draws it `flat`, inside its own card.
export function MultiFactorAuthentication({
    state,
    variant,
    aside,
}: {
    state: MultiFactorAuthenticationState;
    variant?: SectionVariant;
    // Beside its heading, as the profile's sections are.
    aside?: boolean;
}) {
    const panel = usePanel();
    const t = useTranslator();
    const base = `${panel.path}/${BASE}`;

    return (
        <Section
            id={sectionId(t('auth.multi_factor.title'))}
            variant={variant}
            aside={aside}
            title={t('auth.multi_factor.title')}
            description={
                state.isRequired
                    ? `${t('auth.multi_factor.description')} ${t('auth.multi_factor.is_required')}`
                    : t('auth.multi_factor.description')
            }
        >
            <div className="flex flex-col divide-y">
                {state.app && <AppAuthentication base={base} app={state.app} confirmUrl={state.confirmUrl} />}
                {state.email && <EmailAuthentication base={base} email={state.email} />}
                {state.passkeys && <Passkeys base={base} passkeys={state.passkeys} confirmUrl={state.confirmUrl} />}
                {state.providers?.map((provider) => (
                    <HostedProvider key={provider.id} base={base} provider={provider} />
                ))}
            </div>
            <RecoveryCodesDialog />
        </Section>
    );
}

// Of the host's or a plugin's own, such as codes by text message. The server offers the user its actions, such as
// setting it up.
function HostedProvider({ base, provider }: { base: string; provider: MultiFactorAuthenticationProviderState }) {
    const url = `${base}/${encodeURIComponent(provider.id)}`;
    const runner = useActionRunner({ slug: provider.id, resourceUrl: url });
    const triggers = useRef<Record<string, HTMLButtonElement | null>>({});
    return (
        <Factor icon={<ShieldCheckIcon className="size-4" />} title={provider.label} isEnabled={provider.isEnabled}>
            {(provider.actions ?? []).map((action) => {
                const endpoint = `${url}/actions/${encodeURIComponent(action.name)}`;
                return (
                    <Button
                        key={action.name}
                        ref={(element) => {
                            triggers.current[action.name] = element;
                        }}
                        type="button"
                        size="sm"
                        variant={action.color === 'danger' ? 'destructive' : 'outline'}
                        className={cn('h-control-sm', action.color !== 'danger' && controlSurface)}
                        disabled={runner.running === endpoint}
                        onClick={() => runner.run(action, endpoint, triggers.current[action.name] ?? null)}
                    >
                        {action.icon && <Icon name={action.icon} />}
                        {action.label}
                    </Button>
                );
            })}
            {runner.modal}
        </Factor>
    );
}
