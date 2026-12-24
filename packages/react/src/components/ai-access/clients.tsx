import type { AiAccessState, AiClientItem, Translator } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { BotIcon } from 'lucide-react';
import { useState } from 'react';
import { grantText, VISIT } from '@/components/ai-access/grants';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { CredentialRow, useDay } from '@/components/credential-row';
import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// An identity provider grants a client access to a server alone, which the item names.
function managedBy(t: Translator, client: AiClientItem) {
    const issuer = client.servers.find((server) => server.issuer)?.issuer;
    return issuer ? t('ai.clients.managed_by', { issuer }) : undefined;
}

export function Clients({ state, url }: { state: AiAccessState; url: string }) {
    const t = useTranslator();
    const day = useDay();
    const [revoking, setRevoking] = useState<AiClientItem | null>(null);

    return (
        <FieldSet className="min-w-0 gap-0 divide-y">
            <div className="flex min-w-0 flex-col gap-1 px-(--card-spacing) py-4">
                <FieldLegend variant="label" className="mb-0">
                    {t('ai.clients.title')}
                </FieldLegend>
                <FieldDescription>{t('ai.clients.description')}</FieldDescription>
            </div>
            {state.clients.length === 0 ? (
                <p className="px-(--card-spacing) py-4 text-sm text-muted-foreground">{t('ai.clients.empty')}</p>
            ) : (
                <ul className="flex flex-col divide-y">
                    {state.clients.map((client) => (
                        <CredentialRow
                            key={client.id}
                            className="px-(--card-spacing) py-4"
                            icon={
                                client.logoUrl ? (
                                    <img src={client.logoUrl} alt="" className="size-4 rounded-sm" />
                                ) : (
                                    <BotIcon className="size-4" />
                                )
                            }
                            title={client.name}
                            badge={managedBy(t, client)}
                            lines={[
                                ...client.servers.map((server) =>
                                    [server.label, grantText(t, server.grant)].join(' · '),
                                ),
                                [
                                    client.host,
                                    t('ai.clients.connected_at', { date: day(client.connectedAt) }),
                                    client.lastUsedAt
                                        ? t('ai.last_used_at', { date: day(client.lastUsedAt) })
                                        : t('ai.never_used'),
                                ]
                                    .filter(Boolean)
                                    .join(' · '),
                            ]}
                            action={t('ai.revoke')}
                            onAction={() => setRevoking(client)}
                        />
                    ))}
                </ul>
            )}
            <ConfirmDialog
                open={!!revoking}
                onClose={() => setRevoking(null)}
                title={t('ai.clients.revoke_title')}
                description={t('ai.clients.revoke_description', { name: revoking?.name ?? '' })}
                submit={t('ai.revoke')}
                danger
                onConfirm={() => revoking && router.delete(`${url}/${encodeURIComponent(revoking.id)}`, VISIT)}
            />
        </FieldSet>
    );
}
