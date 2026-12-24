<script setup lang="ts">
import type { Discussion, DiscussionMessage as Message, DiscussionUser } from '@halogenhq/core';
import {
    deleteMessage,
    discussionDraftKey,
    editMessage,
    fetchLoaded,
    fetchThread,
    mergeMessages,
    postMessage,
    threads,
    writeLastSeen,
} from '@halogenhq/core/discussions';
import { MessageCircleIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, ref, shallowRef, watch } from 'vue';
import DiscussionComposer from '@/components/discussions/discussion-composer.vue';
import DiscussionMessage from '@/components/discussions/discussion-message.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';
import { usePolling } from '@/lib/use-polling';
import { useRememberedDraft } from '@/lib/use-remembered-draft';

// In the side panel, beside the page, so that the user keeps editing while it is open.
const { discussion, seenKey } = defineProps<{ discussion: Discussion; seenKey: string }>();

const t = useTranslator();
const messages = shallowRef<Message[]>([]);
const before = ref<string | null>(null);
const loaded = ref(false);
const status = ref('');
const draft = useRememberedDraft(discussionDraftKey(discussion.url));
const replyTo = ref<string | null>(null);
const reply = ref('');
const editing = ref<{ id: string; body: string } | null>(null);
const known = new Set<string>();
const drawn = computed(() => threads(messages.value));

function remember(incoming: Message[], announceNew: boolean) {
    const fresh = incoming.filter((message) => !known.has(message.id));
    for (const message of incoming) known.add(message.id);
    messages.value = mergeMessages(messages.value, incoming);
    writeLastSeen(seenKey, incoming.at(-1)?.id);
    const others = fresh.filter((message) => !message.isOwn && !message.deleted);
    if (!announceNew || others.length === 0) return;
    announce(
        others.length === 1
            ? t('discussions.new_message', { name: others[0].author?.name ?? t('discussions.former_user') })
            : t('discussions.new_messages', { count: others.length }),
    );
}

// The newest messages as the sheet opens, and as the page's `discussion` prop reloads, every message shown again back
// to the oldest, so that an edit or a delete of one that an older page brought shows too. The prop's identity changes
// with each reload, live or polled.
watch(
    () => discussion,
    ({ url }, _, onCleanup) => {
        const controller = new AbortController();
        fetchLoaded(url, messages.value[0]?.id ?? null, controller.signal).then(
            (thread) => {
                remember(thread.messages, loaded.value);
                before.value = thread.before ?? null;
                loaded.value = true;
            },
            () => {},
        );
        onCleanup(() => controller.abort());
    },
    { immediate: true },
);

const interval = (discussion.pollingInterval ?? 0) * 1000;
usePolling(interval, () => ({ only: ['discussion'] }), interval > 0);

async function older() {
    if (!before.value) return;
    const thread = await fetchThread(discussion.url, { before: before.value });
    remember(thread.messages, false);
    before.value = thread.before ?? null;
}

function unnotified(keys: Array<number | string>, picked: DiscussionUser[]) {
    if (keys.length === 0) return;
    const names = keys.map((key) => picked.find((user) => user.id === key)?.name ?? String(key));
    status.value = t('discussions.unnotified', { count: names.length, names: names.join(', ') });
}

const send =
    (parentId: string | null) =>
    async (body: string, mentions: Array<number | string>, picked: DiscussionUser[]): Promise<boolean> => {
        status.value = '';
        try {
            const posted = await postMessage(discussion.url, { body, parentId, mentions });
            remember([posted.message], false);
            unnotified(posted.unnotified, picked);
            if (parentId) {
                reply.value = '';
                replyTo.value = null;
            } else {
                draft.value = '';
            }
            return true;
        } catch {
            status.value = t('discussions.failed');
            return false;
        }
    };

const save =
    (id: string) =>
    async (body: string, mentions: Array<number | string>, picked: DiscussionUser[]): Promise<boolean> => {
        status.value = '';
        try {
            const posted = await editMessage(discussion.url, id, { body, mentions });
            remember([posted.message], false);
            unnotified(posted.unnotified, picked);
            editing.value = null;
            return true;
        } catch {
            status.value = t('discussions.failed');
            return false;
        }
    };

async function remove(message: Message) {
    await deleteMessage(discussion.url, message.id);
    remember([{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }], false);
}

const itemOf = (message: Message, isReply: boolean) => ({
    message,
    hasActions: true,
    canReply: !isReply && discussion.canPost,
    onReply: () => (replyTo.value = message.id),
    onEdit: () => (editing.value = { id: message.id, body: message.body ?? '' }),
    onDelete: () => void remove(message),
});
const isEditing = (message: Message) => editing.value?.id === message.id;
const editorOf = (message: Message) => ({
    url: discussion.url,
    modelValue: editing.value?.body ?? '',
    'onUpdate:modelValue': (body: string) => (editing.value = { id: message.id, body }),
    send: save(message.id),
    canCancel: true,
    onCancel: () => (editing.value = null),
    label: t('discussions.composer.label'),
    placeholder: t('discussions.composer.placeholder'),
    submitLabel: t('discussions.composer.save'),
    autofocus: true,
});
</script>

<template>
    <div class="flex-1 overflow-y-auto p-4">
        <Button v-if="before" variant="outline" size="sm" class="mb-4 w-full" @click="() => void older()">
            {{ t('discussions.load_older') }}
        </Button>
        <EmptyState
            v-if="loaded && messages.length === 0"
            size="compact"
            title-as="p"
            :title="t('discussions.empty')"
            :description="t('discussions.empty_description')"
        >
            <template #icon><MessageCircleIcon /></template>
        </EmptyState>
        <ol v-else class="flex flex-col gap-5">
            <li v-for="{ message, replies } in drawn" :key="message.id">
                <DiscussionMessage v-bind="itemOf(message, Boolean(message.parentId))">
                    <template v-if="isEditing(message)" #editor>
                        <DiscussionComposer v-bind="editorOf(message)" />
                    </template>
                </DiscussionMessage>
                <ol
                    v-if="replies.length > 0 || replyTo === message.id"
                    class="mt-5 ms-11 flex flex-col gap-5"
                    :aria-label="t('discussions.replies', { count: replies.length })"
                >
                    <li v-for="each in replies" :key="each.id">
                        <DiscussionMessage v-bind="itemOf(each, true)">
                            <template v-if="isEditing(each)" #editor>
                                <DiscussionComposer v-bind="editorOf(each)" />
                            </template>
                        </DiscussionMessage>
                    </li>
                    <li v-if="replyTo === message.id">
                        <DiscussionComposer
                            v-model="reply"
                            :url="discussion.url"
                            :send="send(message.id)"
                            can-cancel
                            :label="
                                t('discussions.composer.replying_to', {
                                    name: message.author?.name ?? t('discussions.former_user'),
                                })
                            "
                            :placeholder="t('discussions.composer.reply_placeholder')"
                            :submit-label="t('discussions.reply')"
                            autofocus
                            @cancel="replyTo = null"
                        />
                    </li>
                </ol>
            </li>
        </ol>
    </div>
    <div class="border-t p-4">
        <p role="status" class="mb-2 text-xs text-muted-foreground empty:hidden">{{ status }}</p>
        <DiscussionComposer
            v-if="discussion.canPost"
            v-model="draft"
            :url="discussion.url"
            :send="send(null)"
            :label="t('discussions.composer.label')"
            :placeholder="t('discussions.composer.placeholder')"
            :submit-label="t('discussions.composer.send')"
            autofocus
        />
        <p v-else class="text-muted-foreground">{{ t('discussions.composer.read_only') }}</p>
    </div>
</template>
