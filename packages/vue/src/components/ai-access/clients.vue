<script setup lang="ts">
import type { AiAccessState, AiClientItem } from '@halogenhq/core';
import { grantText } from '@halogenhq/core/ai-access';
import { router } from '@inertiajs/vue3';
import { BotIcon } from '@lucide/vue';
import { ref, shallowRef } from 'vue';
import { VISIT } from '@/components/ai-access/grants';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import CredentialRow from '@/components/credential-row.vue';
import EmptyState from '@/components/patterns/empty-state.vue';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { useDay } from '@/lib/use-day';

const { state, url } = defineProps<{ state: AiAccessState; url: string }>();
const t = useTranslator();
const day = useDay();
const revoking = ref(false);
// Kept as its dialog closes, whose words name it.
const revoked = shallowRef<AiClientItem>();

// An identity provider grants a client access to a server alone, which the item names.
function managedBy(client: AiClientItem) {
    const issuer = client.servers.find((server) => server.issuer)?.issuer;
    return issuer ? t('ai.clients.managed_by', { issuer }) : undefined;
}

const lines = (client: AiClientItem) => [
    ...client.servers.map((server) => [server.label, grantText(t, server.grant)].join(' · ')),
    [
        client.host,
        t('ai.clients.connected_at', { date: day(client.connectedAt) }),
        client.lastUsedAt ? t('ai.last_used_at', { date: day(client.lastUsedAt) }) : t('ai.never_used'),
    ]
        .filter(Boolean)
        .join(' · '),
];

function ask(client: AiClientItem) {
    revoked.value = client;
    revoking.value = true;
}
function revoke() {
    if (revoked.value) router.delete(`${url}/${encodeURIComponent(revoked.value.id)}`, VISIT);
}
</script>

<template>
    <FieldSet class="min-w-0 gap-0 divide-y">
        <div class="flex min-w-0 flex-col gap-1 px-(--card-spacing) py-4">
            <FieldLegend variant="label" class="mb-0">{{ t('ai.clients.title') }}</FieldLegend>
        </div>
        <EmptyState v-if="state.clients.length === 0" size="compact" :title="t('ai.clients.empty')" title-as="p" />
        <ul v-else class="flex flex-col divide-y">
            <CredentialRow
                v-for="client in state.clients"
                :key="client.id"
                class="px-(--card-spacing) py-4"
                :title="client.name"
                :badge="managedBy(client)"
                :lines="lines(client)"
                :action="t('ai.revoke')"
                @action="ask(client)"
            >
                <template #icon>
                    <img v-if="client.logoUrl" :src="client.logoUrl" alt="" class="size-4 rounded-sm" />
                    <BotIcon v-else class="size-4" />
                </template>
            </CredentialRow>
        </ul>
        <ConfirmDialog
            v-model:open="revoking"
            :title="t('ai.clients.revoke_title')"
            :description="t('ai.clients.revoke_description', { name: revoked?.name ?? '' })"
            :submit="t('ai.revoke')"
            danger
            @confirm="revoke"
        />
    </FieldSet>
</template>
