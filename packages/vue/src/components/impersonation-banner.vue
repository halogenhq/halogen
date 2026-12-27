<script setup lang="ts">
import { afterVisits } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { useAuth } from '@/lib/panel-context';

// Every page shows it while another user acts as the logged-in one, as the shared `auth.impersonation` tells.
const auth = useAuth();
const t = useTranslator();
const stopping = ref(false);

// The stop logs the impersonator back in, which a write or a visit still in flight would undo in a session that the
// cookie holds, as its answer carries the impersonated user's.
async function stop(url: string) {
    stopping.value = true;
    await afterVisits();
    router.delete(url, { onFinish: () => (stopping.value = false), onSuccess: () => router.flushAll() });
}
</script>

<template>
    <Banner
        v-if="auth.impersonation && auth.user"
        tone="warning"
        class="rounded-none border-x-0 border-t-0 px-4 sm:px-6 xl:px-8 print:hidden"
    >
        {{ t('auth.impersonation.banner', { name: auth.user.name }) }}
        <template #actions>
            <Button
                type="button"
                variant="outline"
                size="sm"
                :disabled="stopping"
                @click="stop(auth.impersonation.stopUrl)"
            >
                {{ t('auth.impersonation.stop') }}
            </Button>
        </template>
    </Banner>
</template>
