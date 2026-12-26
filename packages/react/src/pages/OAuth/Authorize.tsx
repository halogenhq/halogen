import { translator, type OauthAuthorizeProps, type SharedProps } from '@halogenhq/core';
import { clientSite } from '@halogenhq/core/ai-access';
import { router } from '@inertiajs/react';
import { useId, useState } from 'react';
import { Narrowing, toggled } from '@/components/narrowing';
import { SubmitButton } from '@/components/submit-button';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/patterns/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = OauthAuthorizeProps;

// A logged-in user lets a client act as them at one of the panel's servers, its MCP server or its HTTP API. Allow and
// Deny both post the answer, and the server sends the browser back to the client.
export default function Authorize(props: Props) {
    const { url, request, client, server, redirectUri, scopes, resources, tenantOptions } = props;
    const t = useTranslator();
    const site = clientSite(client);
    const id = useId();
    const [ticked, setTicked] = useState(() => scopes.map((scope) => scope.scope));
    const [chosenResources, setChosenResources] = useState(() =>
        props.selectedResources.length > 0 ? props.selectedResources : null,
    );
    const [chosenTenants, setChosenTenants] = useState(props.selectedTenants ?? null);
    const [pending, setPending] = useState<'allow' | 'deny'>();

    const answer = (allow: boolean) => {
        setPending(allow ? 'allow' : 'deny');
        router.post(
            url,
            { request, allow, scopes: ticked, resources: chosenResources ?? [], tenants: chosenTenants ?? [] },
            { onFinish: () => setPending(undefined) },
        );
    };
    const canAllow = ticked.length > 0 && chosenResources?.length !== 0 && chosenTenants?.length !== 0;

    return (
        <>
            <div className="flex items-center gap-3">
                <Avatar size="lg">
                    {client.logoUri && <AvatarImage src={client.logoUri} alt="" referrerPolicy="no-referrer" />}
                    <AvatarFallback>{client.name.slice(0, 2).toUpperCase()}</AvatarFallback>
                </Avatar>
                <div className="flex min-w-0 flex-col">
                    <span className="font-medium wrap-anywhere">{client.name}</span>
                    {site ? (
                        <a
                            href={site}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="w-fit text-sm wrap-anywhere text-muted-foreground underline underline-offset-4 hover:text-foreground"
                        >
                            {client.host}
                        </a>
                    ) : (
                        <span className="text-sm wrap-anywhere text-muted-foreground">{client.host}</span>
                    )}
                </div>
            </div>
            <p className="text-sm text-muted-foreground">{t('oauth.consent.host', { host: client.host })}</p>
            <p className="text-sm text-muted-foreground">{t('oauth.consent.server', { server: server.label })}</p>
            <FieldGroup>
                <FieldSet className="pointer-coarse:gap-6">
                    <FieldLegend variant="label">{t('oauth.consent.scopes')}</FieldLegend>
                    {scopes.map((scope) => (
                        <Field key={scope.scope} orientation="horizontal">
                            <Checkbox
                                id={`${id}-scope-${scope.scope}`}
                                checked={ticked.includes(scope.scope)}
                                disabled={scope.isGranted || pending !== undefined}
                                onCheckedChange={(on) => setTicked((list) => toggled(list, scope.scope, on === true))}
                            />
                            <FieldContent>
                                <FieldLabel htmlFor={`${id}-scope-${scope.scope}`} className="font-normal">
                                    {scope.label}
                                </FieldLabel>
                                {scope.isGranted && <FieldDescription>{t('oauth.consent.granted')}</FieldDescription>}
                            </FieldContent>
                        </Field>
                    ))}
                </FieldSet>
                {resources.length > 0 && (
                    <Narrowing
                        id={`${id}-resource`}
                        legend={t('oauth.consent.resources')}
                        all={t('oauth.consent.all_resources')}
                        some={t('oauth.consent.chosen_resources')}
                        options={resources.map(({ slug, label }) => ({ value: slug, label }))}
                        chosen={chosenResources}
                        onChosen={setChosenResources}
                        disabled={pending !== undefined}
                    />
                )}
                {!!tenantOptions?.length && (
                    <Narrowing
                        id={`${id}-tenant`}
                        legend={t('oauth.consent.tenants')}
                        all={t('oauth.consent.all_tenants')}
                        some={t('oauth.consent.chosen_tenants')}
                        options={tenantOptions}
                        chosen={chosenTenants}
                        onChosen={setChosenTenants}
                        disabled={pending !== undefined}
                    />
                )}
            </FieldGroup>
            <p className="text-sm break-all text-muted-foreground">
                {t('oauth.consent.redirect', { uri: redirectUri })}
            </p>
            <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
                <Button variant="outline" disabled={pending !== undefined} onClick={() => answer(false)}>
                    {t('oauth.consent.deny')}
                </Button>
                <SubmitButton
                    pending={pending === 'allow'}
                    disabled={!canAllow || pending !== undefined}
                    onClick={() => answer(true)}
                >
                    {t('oauth.consent.allow')}
                </SubmitButton>
            </div>
        </>
    );
}

Authorize.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    const client = props.client.name;
    return [
        AuthLayout,
        {
            title: t('oauth.consent.title', { client }),
            description: t(props.isStepUp ? 'oauth.consent.step_up' : 'oauth.consent.description', { client }),
        },
    ];
};
