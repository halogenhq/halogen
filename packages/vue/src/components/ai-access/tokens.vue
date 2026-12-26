<script lang="ts">
// The confirm page returns to the profile with it, which opens New token again.
const RESUME = 'new_token';
</script>

<script setup lang="ts">
import type { AccessTokenItem, AiAccessState } from '@halogenhq/core';
import { grantText } from '@halogenhq/core/ai-access';
import { router } from '@inertiajs/vue3';
import { ref, shallowRef } from 'vue';
import { VISIT } from '@/components/ai-access/grants';
import NewToken from '@/components/ai-access/new-token.vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import CredentialRow from '@/components/credential-row.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { useDay } from '@/lib/use-day';
import { useResumed } from '@/lib/use-resumed';

const { state, url } = defineProps<{ state: AiAccessState; url: string }>();
const t = useTranslator();
const day = useDay();
const creating = ref(false);
const pending = ref(false);
const revoking = ref(false);
// Kept as its dialog closes, whose words name it.
const revoked = shallowRef<AccessTokenItem>();
useResumed(
    RESUME,
    () => !!state.newToken,
    () => (creating.value = true),
);

const lines = (token: AccessTokenItem) => [
    grantText(t, token.grant),
    [
        t('ai.created_at', { date: day(token.createdAt) }),
        token.lastUsedAt ? t('ai.last_used_at', { date: day(token.lastUsedAt) }) : t('ai.never_used'),
        token.isExpired ? null : t('ai.tokens.expires_at', { date: day(token.expiresAt) }),
    ]
        .filter(Boolean)
        .join(' · '),
];

function ask(token: AccessTokenItem) {
    revoked.value = token;
    revoking.value = true;
}
function revoke() {
    if (revoked.value) router.delete(`${url}/${encodeURIComponent(revoked.value.id)}`, VISIT);
}
</script>

<template>
    <!-- A field set grows to its longest word, or to a name on one line, unless it is told not to. -->
    <FieldSet class="min-w-0 gap-0 divide-y">
        <div class="flex flex-wrap items-start justify-between gap-3 px-(--card-spacing) py-4">
            <div class="flex min-w-0 flex-[1_1_12rem] flex-col gap-1">
                <FieldLegend variant="label" class="mb-0">{{ t('ai.tokens.title') }}</FieldLegend>
                <FieldDescription>{{ t('ai.tokens.description') }}</FieldDescription>
            </div>
            <Button v-if="state.newToken" variant="outline" @click="creating = true">{{ t('ai.tokens.new') }}</Button>
        </div>
        <EmptyState v-if="state.tokens.length === 0" size="compact" :title="t('ai.tokens.empty')" title-as="p" />
        <ul v-else class="flex flex-col divide-y">
            <CredentialRow
                v-for="token in state.tokens"
                :key="token.id"
                class="px-(--card-spacing) py-4"
                :title="token.name"
                :badge="token.isExpired ? t('ai.tokens.expired') : undefined"
                :lines="lines(token)"
                :action="t('ai.revoke')"
                @action="ask(token)"
            />
        </ul>
        <ResponsiveDialog
            v-if="state.newToken"
            :open="creating"
            :container="body"
            @update:open="(next: boolean) => pending || (creating = next)"
        >
            <ResponsiveDialogContent>
                <NewToken v-model:pending="pending" :url="url" :options="state.newToken" @done="creating = false" />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
        <ConfirmDialog
            v-model:open="revoking"
            :title="t('ai.tokens.revoke_title')"
            :description="t('ai.tokens.revoke_description', { name: revoked?.name ?? '' })"
            :submit="t('ai.revoke')"
            danger
            @confirm="revoke"
        />
    </FieldSet>
</template>
