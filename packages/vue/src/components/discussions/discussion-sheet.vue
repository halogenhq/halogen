<script setup lang="ts">
import {
    errorMessage,
    type Discussion,
    type DiscussionAssistant,
    type DiscussionMessage as Message,
    type DiscussionUser,
    type Resource,
} from '@halogenhq/core';
import { contextOffers, shareContext, subscribeToContextOffers } from '@halogenhq/core/assistant-context';
import {
    answerNews,
    answerToShow,
    askAgain,
    bringIntoView,
    deleteMessage,
    discussionDraftKey,
    editMessage,
    fetchLoaded,
    fetchThread,
    focusMessage,
    isInView,
    isUnfinished,
    mergeMessages,
    muteOf,
    muteThread,
    newestSeen,
    postMessage,
    reloadMessages,
    threads,
    writeLastSeen,
} from '@halogenhq/core/discussions';
import { usePage } from '@inertiajs/vue3';
import { MessageCircleIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
import { askInAssistant } from '@/components/assistant/assistant-button';
import DiscussionComposer from '@/components/discussions/discussion-composer.vue';
import DiscussionMessage from '@/components/discussions/discussion-message.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { useIsLive, usePolling } from '@/lib/use-polling';
import { useRememberedDraft } from '@/lib/use-remembered-draft';
import { useSnapshot } from '@/lib/use-snapshot';

const NEWS = {
    running: 'discussions.assistant.running',
    completed: 'assistant.answered',
    failed: 'discussions.assistant.failed',
} as const;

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
const assistant = shallowRef<DiscussionAssistant>();
// Why the server took no question, under the message that it answers or under none.
const refusal = shallowRef<{ parentId: string | null; reason: string }>();
const page = usePage<{ resource?: Resource }>();
const panel = usePanel();
const record = useSnapshot({ subscribe: subscribeToContextOffers, getSnapshot: contextOffers }, (offers) =>
    offers.find((offer) => offer.type === 'record'),
);
const known = new Set<string>();
const drawn = computed(() => threads(messages.value));
const list = useTemplateRef('list');
let hasAsked = false;

async function show(id: string) {
    await nextTick();
    bringIntoView(list.value, id);
}

function remember(incoming: Message[], announceNew: boolean) {
    const fresh = incoming.filter((message) => !known.has(message.id));
    for (const message of incoming) known.add(message.id);
    messages.value = mergeMessages(messages.value, incoming);
    writeLastSeen(seenKey, newestSeen(incoming));
    const others = fresh.filter((message) => !message.isOwn && !message.deleted && !message.answer);
    if (!announceNew || others.length === 0) return;
    announce(
        others.length === 1
            ? t('discussions.new_message', { name: others[0].author?.name ?? t('discussions.former_user') })
            : t('discussions.new_messages', { count: others.length }),
    );
}

// The newest messages as the sheet opens, and as the page's `discussion` prop reloads, every message shown again back
// to the oldest, so that an edit or a delete of one that an older page brought shows too. The prop's identity changes
// with each reload, live or polled. The live event of a write leaves out who made it.
const writes = ref(0);
watch(
    [() => discussion, writes],
    ([{ url }], _, onCleanup) => {
        const controller = new AbortController();
        fetchLoaded(url, messages.value[0]?.id ?? null, controller.signal).then(
            (thread) => {
                const news = loaded.value ? answerNews(messages.value, thread.messages) : undefined;
                const answer = answerToShow(messages.value, thread.messages, hasAsked, (id) =>
                    isInView(list.value, id),
                );
                hasAsked = false;
                messages.value = reloadMessages(messages.value, thread.messages);
                remember(thread.messages, loaded.value);
                assistant.value = thread.assistant;
                if (news) announce(t(NEWS[news]));
                before.value = thread.before ?? null;
                loaded.value = true;
                if (answer) void show(answer);
            },
            () => {},
        );
        onCleanup(() => controller.abort());
    },
    { immediate: true },
);

const interval = (discussion.pollingInterval ?? 0) * 1000;
const isLive = useIsLive(['discussion']);
usePolling(
    interval,
    () => ({ only: ['discussion'] }),
    () => interval > 0 && !isLive.value,
);

async function older() {
    if (!before.value) return;
    const thread = await fetchThread(discussion.url, { before: before.value });
    remember(thread.messages, false);
    before.value = thread.before ?? null;
    if (thread.before || !thread.messages[0]) return;
    await nextTick();
    focusMessage(thread.messages[0].id);
}

function unnotified(keys: Array<number | string>, picked: DiscussionUser[]) {
    if (keys.length === 0) return;
    const names = keys.map((key) => picked.find((user) => user.id === key)?.name ?? String(key));
    status.value = t('discussions.unnotified', { count: names.length, names: names.join(', ') });
}

const send =
    (parentId: string | null) =>
    async (
        body: string,
        mentions: Array<number | string>,
        picked: DiscussionUser[],
        asksAssistant: boolean,
    ): Promise<boolean> => {
        status.value = '';
        refusal.value = undefined;
        try {
            const posted = await postMessage(discussion.url, {
                body,
                parentId,
                mentions,
                ...(asksAssistant && { asksAssistant }),
            });
            remember([posted.message], false);
            announce(t('discussions.sent'));
            unnotified(posted.unnotified, picked);
            if (parentId) {
                reply.value = '';
                replyTo.value = null;
                await nextTick();
                focusMessage(posted.message.id);
            } else {
                draft.value = '';
            }
            void show(posted.message.id);
            if (asksAssistant) {
                hasAsked = true;
                writes.value += 1;
            }
            return true;
        } catch (failure) {
            const reason = asksAssistant && errorMessage(failure);
            if (reason) refusal.value = { parentId, reason };
            else status.value = t('discussions.failed');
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
            announce(t('discussions.saved'));
            unnotified(posted.unnotified, picked);
            await closeEditor();
            return true;
        } catch {
            status.value = t('discussions.failed');
            return false;
        }
    };

async function closeEditor() {
    const id = editing.value?.id;
    editing.value = null;
    await nextTick();
    if (id) focusMessage(id, 'edit');
}
async function closeReply(id: string) {
    replyTo.value = null;
    await nextTick();
    focusMessage(id, 'reply');
}

// The control that the user pressed goes with the answer that it was on.
const composer = useTemplateRef('composer');
const focusComposer = () => composer.value?.querySelector('textarea')?.focus();

async function tryAgain(message: Message) {
    status.value = '';
    try {
        await askAgain(discussion.url, message.id);
        focusComposer();
        hasAsked = true;
        writes.value += 1;
    } catch (failure) {
        status.value = errorMessage(failure) ?? t('discussions.failed');
    }
}

async function remove(message: Message) {
    await deleteMessage(discussion.url, message.id);
    if (isUnfinished(message)) {
        focusComposer();
        messages.value = messages.value.filter((each) => each.id !== message.id);
        writes.value += 1;
        return;
    }
    remember([{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }], false);
    await nextTick();
    focusMessage(message.id);
    announce(t('discussions.deleted'));
}

async function mute(message: Message) {
    status.value = '';
    const isMuted = !message.isMuted;
    try {
        await muteThread(discussion.url, message.id, isMuted);
        remember([{ ...message, isMuted }], false);
        void toast({
            status: 'success',
            title: t(isMuted ? 'discussions.muted' : 'discussions.unmuted'),
            body: isMuted ? t('discussions.muted.body') : undefined,
        });
    } catch (failure) {
        status.value = errorMessage(failure) ?? t('network.write_failed');
    }
}

const itemOf = (message: Message, isReply: boolean, isMuted?: boolean) => ({
    message,
    hasActions: true,
    canReply: !isReply && discussion.canPost,
    onReply: () => (replyTo.value = message.id),
    onEdit: () => (editing.value = { id: message.id, body: message.body ?? '' }),
    onDelete: () => void remove(message),
    isMuted,
    onMute: () => void mute(message),
    canAskAgain: assistant.value !== undefined,
    onAskAgain: () => void tryAgain(message),
});
const asking = computed(() => {
    const offer = panel.value.assistant && record.value;
    return (
        assistant.value && {
            ...assistant.value,
            label: page.props.resource?.modelLabel ?? '',
            onAskPrivately: offer
                ? (question: string) => {
                      shareContext(offer, true);
                      askInAssistant(question);
                  }
                : undefined,
        }
    );
});
const refusedUnder = (parentId: string | null) =>
    refusal.value?.parentId === parentId ? refusal.value.reason : undefined;
const isEditing = (message: Message) => editing.value?.id === message.id;
const editorOf = (message: Message) => ({
    url: discussion.url,
    modelValue: editing.value?.body ?? '',
    'onUpdate:modelValue': (body: string) => (editing.value = { id: message.id, body }),
    send: save(message.id),
    canCancel: true,
    onCancel: () => void closeEditor(),
    label: t('discussions.composer.label'),
    placeholder: t('discussions.composer.placeholder'),
    submitLabel: t('discussions.composer.save'),
    autofocus: true,
});
</script>

<template>
    <div ref="list" class="flex-1 overflow-y-auto p-4 motion-safe:scroll-smooth">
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
                <DiscussionMessage v-bind="itemOf(message, Boolean(message.parentId), muteOf({ message, replies }))">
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
                            :assistant="asking"
                            :error="refusedUnder(message.id)"
                            can-cancel
                            @update:model-value="refusal = undefined"
                            :label="
                                t('discussions.composer.replying_to', {
                                    name: message.author?.name ?? t('discussions.former_user'),
                                })
                            "
                            :placeholder="t('discussions.composer.reply_placeholder')"
                            :submit-label="t('discussions.reply')"
                            autofocus
                            @cancel="() => void closeReply(message.id)"
                        />
                    </li>
                </ol>
            </li>
        </ol>
    </div>
    <div ref="composer" class="border-t p-4">
        <p role="status" class="mb-2 text-xs text-muted-foreground empty:hidden">{{ status }}</p>
        <DiscussionComposer
            v-if="discussion.canPost"
            v-model="draft"
            :url="discussion.url"
            :send="send(null)"
            :assistant="asking"
            :error="refusedUnder(null)"
            @update:model-value="refusal = undefined"
            :label="t('discussions.composer.label')"
            :placeholder="t('discussions.composer.placeholder')"
            :submit-label="t('discussions.composer.send')"
            autofocus
        />
        <p v-else class="text-muted-foreground">{{ t('discussions.composer.read_only') }}</p>
    </div>
</template>
