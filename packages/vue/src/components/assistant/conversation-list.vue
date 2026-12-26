<script setup lang="ts">
import type { Conversation } from '@halogenhq/core';
import { CONVERSATION_TITLE_LIMIT, createConversationList } from '@halogenhq/core/assistant';
import { announce } from '@ui-sdk/core';
import { onMounted, ref, shallowRef, useTemplateRef, watch, watchEffect } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import RenameDialog from '@/components/rename-dialog.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';
import ConversationRow from './conversation-row.vue';

const { conversationsUrl, current } = defineProps<{ conversationsUrl: string; current?: string }>();
const emit = defineEmits<{ open: [id: string]; deleted: [] }>();
const t = useTranslator();
const options = () => ({
    conversationsUrl,
    t,
    onFailure: (title: string) => void toast({ status: 'danger', title }),
});
const session = createConversationList(options());
watchEffect(() => session.setOptions(options()));
onMounted(() => void session.load());
const list = useSnapshot(session, (snapshot) => snapshot);

const acting = shallowRef<Conversation>();
const renaming = ref(false);
const deleting = ref(false);
function rename(conversation: Conversation) {
    acting.value = conversation;
    renaming.value = true;
}
function askToDelete(conversation: Conversation) {
    acting.value = conversation;
    deleting.value = true;
}

// The focus goes to the first conversation that Show more brings, back to a row's menu after its dialog, and to a
// neighbour after a delete.
const root = useTemplateRef('root');
let added: number | null = null;
const buttons = (index: number) => root.value?.querySelectorAll('[data-item]')[index]?.querySelectorAll('button');
function afterDialog(deleted: boolean) {
    const index = list.value.conversations.findIndex(({ id }) => id === acting.value?.id);
    if (!deleted) return buttons(index)?.[1];
    return buttons(index + 1)?.[0] ?? buttons(index - 1)?.[0] ?? root.value;
}
watch(
    () => list.value.conversations,
    () => {
        if (added !== null) buttons(added)?.[0].focus();
        added = null;
    },
    { flush: 'post' },
);
async function loadMore() {
    added = list.value.conversations.length;
    await session.load();
    if (session.getSnapshot().failed) added = null;
}
async function remove(id: string) {
    if (!(await session.remove(id))) return;
    announce(t('assistant.history.deleted'));
    if (id === current) emit('deleted');
}
</script>

<template>
    <div ref="root" tabindex="-1" class="flex flex-col gap-1 outline-none">
        <ul
            v-if="list.conversations.length > 0"
            class="flex flex-col gap-0.5"
            :aria-label="t('assistant.history.title')"
        >
            <ConversationRow
                v-for="conversation in list.conversations"
                :key="conversation.id"
                :conversation="conversation"
                :is-current="conversation.id === current"
                @open="emit('open', conversation.id)"
                @rename="rename(conversation)"
                @delete="askToDelete(conversation)"
            />
        </ul>
        <div
            v-else-if="list.loading"
            role="status"
            :aria-label="t('assistant.history.loading')"
            class="flex flex-col gap-3 p-2"
        >
            <Skeleton v-for="row in 3" :key="row" aria-hidden="true" class="h-9 w-full" />
        </div>
        <EmptyState
            v-else-if="!list.failed && !list.hasMore"
            size="compact"
            title-as="p"
            :title="t('assistant.history.empty')"
        />
        <p v-if="list.failed" role="alert" class="px-2 py-1 text-destructive">{{ t('assistant.history.failed') }}</p>
        <Button
            v-if="list.failed || (list.hasMore && list.conversations.length > 0)"
            variant="ghost"
            size="sm"
            :aria-busy="list.loading || undefined"
            @click="loadMore"
        >
            {{ t(list.failed ? 'assistant.try_again' : 'assistant.history.more') }}
        </Button>
        <template v-if="acting">
            <RenameDialog
                v-if="renaming"
                :title="acting.title"
                :limit="CONVERSATION_TITLE_LIMIT"
                :rename="(title) => session.rename(acting!.id, title)"
                :final-focus="() => afterDialog(false)"
                @close="renaming = false"
            />
            <ConfirmDialog
                v-model:open="deleting"
                :title="t('screens.delete.heading', { title: acting.title })"
                :description="t('table.delete.description')"
                :submit="t('actions.delete')"
                danger
                :final-focus="afterDialog"
                @confirm="remove(acting.id)"
            />
        </template>
    </div>
</template>
