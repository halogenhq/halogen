<script setup lang="ts">
import type { RegisteredPasskey } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { KeyRoundIcon } from '@lucide/vue';
import { ref, shallowRef } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import CredentialRow from '@/components/credential-row.vue';
import AddPasskey from '@/components/multi-factor/add-passkey.vue';
import Factor from '@/components/multi-factor/factor.vue';
import { VISIT } from '@/components/multi-factor/visit';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { useTranslator } from '@/lib/i18n';
import { useDay } from '@/lib/use-day';

const { base, passkeys, confirmUrl } = defineProps<{
    base: string;
    passkeys: RegisteredPasskey[];
    confirmUrl: string;
}>();
const t = useTranslator();
const day = useDay();
const adding = ref(false);
const removing = ref(false);
// Kept as its dialog closes, whose words name it.
const removed = shallowRef<RegisteredPasskey>();

const line = (passkey: RegisteredPasskey) =>
    [
        t('auth.multi_factor.passkey.added_on', { date: day(passkey.createdAt) }),
        passkey.lastUsedAt && t('auth.multi_factor.passkey.last_used', { date: day(passkey.lastUsedAt) }),
    ]
        .filter(Boolean)
        .join(' · ');

function ask(passkey: RegisteredPasskey) {
    removed.value = passkey;
    removing.value = true;
}
function remove() {
    if (removed.value) router.delete(`${base}/passkeys/${encodeURIComponent(removed.value.id)}`, VISIT);
}
</script>

<template>
    <Factor
        :title="t('auth.multi_factor.passkey.label')"
        :description="t('auth.multi_factor.passkey.description')"
        :is-enabled="passkeys.length > 0"
    >
        <template #icon><KeyRoundIcon class="size-4" /></template>
        <template v-if="passkeys.length > 0" #details>
            <ul class="mt-2 flex flex-col gap-2">
                <CredentialRow
                    v-for="passkey in passkeys"
                    :key="passkey.id"
                    class="rounded-lg border px-3 py-2"
                    :title="passkey.name"
                    :lines="[line(passkey)]"
                    :action="t('auth.multi_factor.passkey.remove')"
                    @action="ask(passkey)"
                />
            </ul>
        </template>
        <Button variant="outline" @click="adding = true">{{ t('auth.multi_factor.passkey.add') }}</Button>
        <ResponsiveDialog v-model:open="adding">
            <ResponsiveDialogContent>
                <AddPasskey v-if="adding" :base="base" :confirm-url="confirmUrl" @done="adding = false" />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
        <ConfirmDialog
            v-model:open="removing"
            :title="t('auth.multi_factor.passkey.remove_heading', { name: removed?.name ?? '' })"
            :description="t('auth.multi_factor.passkey.remove_description')"
            :submit="t('auth.multi_factor.passkey.remove')"
            danger
            @confirm="remove"
        />
    </Factor>
</template>
