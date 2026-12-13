import { translator, type MessageKey, type OauthAuthorizeProps, type SharedProps } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useId, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { SubmitButton } from '@/components/submit-button';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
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
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = OauthAuthorizeProps;

/**
 * The consent page, where a logged-in user lets an MCP client act as them: it names the client, its host and where it
 * sends the user back, and lists the scopes it asks for, which the user may untick, on every resource they can open or
 * on the ones they pick. Allow and Deny both post the answer, and the server sends the browser back to the client.
 */
export default function Authorize({ url, request, client, redirectUri, scopes, resources, selectedResources }: Props) {
    const t = useTranslator();
    const id = useId();
    const [ticked, setTicked] = useState(() => scopes.map((scope) => scope.scope));
    const [narrowed, setNarrowed] = useState(selectedResources.length > 0);
    const [chosen, setChosen] = useState(selectedResources);
    const [pending, setPending] = useState<'allow' | 'deny'>();

    const answer = (allow: boolean) => {
        setPending(allow ? 'allow' : 'deny');
        router.post(
            url,
            { request, allow, scopes: ticked, resources: narrowed ? chosen : [] },
            { onFinish: () => setPending(undefined) },
        );
    };
    const toggle = <T,>(list: T[], value: T, on: boolean) =>
        on ? [...list, value] : list.filter((candidate) => candidate !== value);
    const canAllow = ticked.length > 0 && (!narrowed || chosen.length > 0);

    return (
        <div className="flex flex-col gap-6">
            <div className="flex items-center gap-3">
                <Avatar size="lg">
                    {client.logoUri && <AvatarImage src={client.logoUri} alt="" referrerPolicy="no-referrer" />}
                    <AvatarFallback>{client.name.slice(0, 2).toUpperCase()}</AvatarFallback>
                </Avatar>
                <div className="flex min-w-0 flex-col">
                    <span className="font-medium">{client.name}</span>
                    <span className="truncate text-sm text-muted-foreground">{client.host}</span>
                </div>
            </div>
            <p className="text-sm text-muted-foreground">{t('oauth.consent.host', { host: client.host })}</p>
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant="label">{t('oauth.consent.scopes')}</FieldLegend>
                    {scopes.map((scope) => (
                        <Field key={scope.scope} orientation="horizontal">
                            <Checkbox
                                id={`${id}-scope-${scope.scope}`}
                                checked={ticked.includes(scope.scope)}
                                disabled={scope.isGranted || pending !== undefined}
                                onCheckedChange={(on) => setTicked((list) => toggle(list, scope.scope, on === true))}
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
                    <FieldSet>
                        <FieldLegend variant="label" id={`${id}-resources`}>
                            {t('oauth.consent.resources')}
                        </FieldLegend>
                        <RadioGroup
                            value={narrowed ? 'chosen' : 'all'}
                            onValueChange={(next) => setNarrowed(next === 'chosen')}
                            aria-labelledby={`${id}-resources`}
                            disabled={pending !== undefined}
                        >
                            {(['all', 'chosen'] as const).map((option) => (
                                <Field key={option} orientation="horizontal">
                                    <RadioGroupItem id={`${id}-resources-${option}`} value={option} />
                                    <FieldLabel htmlFor={`${id}-resources-${option}`} className="font-normal">
                                        {t(RESOURCE_CHOICES[option])}
                                    </FieldLabel>
                                </Field>
                            ))}
                        </RadioGroup>
                        {narrowed && (
                            <div className="grid gap-3 ps-6 sm:grid-cols-2">
                                {resources.map((resource) => (
                                    <Field key={resource.slug} orientation="horizontal">
                                        <Checkbox
                                            id={`${id}-resource-${resource.slug}`}
                                            checked={chosen.includes(resource.slug)}
                                            disabled={pending !== undefined}
                                            onCheckedChange={(on) =>
                                                setChosen((list) => toggle(list, resource.slug, on === true))
                                            }
                                        />
                                        <FieldLabel htmlFor={`${id}-resource-${resource.slug}`} className="font-normal">
                                            {resource.label}
                                        </FieldLabel>
                                    </Field>
                                ))}
                            </div>
                        )}
                    </FieldSet>
                )}
            </FieldGroup>
            <p className="text-sm break-all text-muted-foreground">
                {t('oauth.consent.redirect', { uri: redirectUri })}
            </p>
            <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
                <Button
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    disabled={pending !== undefined}
                    onClick={() => answer(false)}
                >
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
        </div>
    );
}

/** The labels of the two ways to scope the grant: every resource the user can open, or the ones they pick. */
const RESOURCE_CHOICES: Record<'all' | 'chosen', MessageKey> = {
    all: 'oauth.consent.all_resources',
    chosen: 'oauth.consent.chosen_resources',
};

Authorize.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    const client = props.client.name;
    return {
        title: t('oauth.consent.title', { client }),
        description: t(props.isStepUp ? 'oauth.consent.step_up' : 'oauth.consent.description', { client }),
    };
};
