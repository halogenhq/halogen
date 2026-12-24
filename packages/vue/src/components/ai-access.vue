<script setup lang="ts">
import type { AiAccessState } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import AiClients from '@/components/ai-access/clients.vue';
import AiTokens from '@/components/ai-access/tokens.vue';
import { sectionId } from '@/components/fields/section.vue';
import { Section } from '@/components/patterns/section';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The state is the page's own without one: the page sends no `aiAccess` prop in a panel that keeps no personal access
// tokens and has no OAuth server. On another user's View page, an admin sees and revokes the user's tokens and clients,
// and creates none.
const { state: given } = defineProps<{ state?: AiAccessState }>();
const page = usePage<{ aiAccess?: AiAccessState | null }>();
const state = computed(() => given ?? page.props.aiAccess);
const t = useTranslator();
</script>

<template>
    <!-- A region, which a page reaches among its others. The user's own sits on their profile, beside its heading as the
        profile's sections do. -->
    <Section
        v-if="state"
        :id="sectionId(t('ai.title'))"
        role="region"
        :aside="state.isOwn"
        :title="t('ai.title')"
        :description="state.isOwn ? t('ai.description') : undefined"
    >
        <div
            :class="
                cn(
                    '-mx-(--card-spacing) -mb-(--card-spacing) flex flex-col divide-y',
                    state.isOwn ? '-mt-(--card-spacing)' : 'border-t',
                )
            "
        >
            <AiTokens v-if="state.tokensUrl" :state="state" :url="state.tokensUrl" />
            <AiClients v-if="state.clientsUrl" :state="state" :url="state.clientsUrl" />
        </div>
    </Section>
</template>
