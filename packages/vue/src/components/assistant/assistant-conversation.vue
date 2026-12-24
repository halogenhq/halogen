<script lang="ts">
import type { ApprovalsWrite, ConversationMessage, ConversationMessageWrite } from '@halogenhq/core';

// The newest part of an answer that shows how it goes: its text as it comes, or a call that runs.
function showsProgress(message: ConversationMessage | undefined): boolean {
    const part = message?.role === 'assistant' ? message.parts.at(-1) : undefined;
    return (
        (part?.type === 'text' && part.state === 'streaming') ||
        (part?.type === 'dynamic-tool' && (part.state === 'input-available' || part.state === 'approval-responded'))
    );
}
</script>

<script setup lang="ts">
import { SquarePenIcon } from '@lucide/vue';
import { computed, onBeforeUnmount, onMounted, useTemplateRef } from 'vue';
import Composer from '@/components/assistant/composer.vue';
import Message from '@/components/assistant/message.vue';
import StateLine from '@/components/assistant/state-line.vue';
import { useConversation } from '@/components/assistant/use-conversation';
import { Button } from '@/components/patterns/button';
import Spinner from '@/components/patterns/spinner.vue';
import { NameTip } from '@/components/patterns/tip';
import {
    MessageScroller,
    MessageScrollerContent,
    MessageScrollerItem,
    MessageScrollerViewport,
    useMessageScroller,
} from '@/components/ui/message-scroller';
import { Trace, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import AssistantStart from './assistant-start.vue';
import { useAnnouncements } from './use-announcements';

const { tools } = defineProps<{ tools?: HTMLElement | null }>();
const emit = defineEmits<{ composer: [focus: (() => void) | null] }>();

const t = useTranslator();
const panel = usePanel();
const conversationsUrl = computed(() => panel.value.assistant?.conversationsUrl ?? '');
const { conversation, session, opening, restart } = useConversation(() => conversationsUrl.value);
const messages = computed(() => conversation.value.messages);
const reading = computed(() => conversation.value.reading);
const last = computed(() => messages.value.at(-1));
const status = computed(() => (last.value?.role === 'assistant' ? last.value.metadata.status : undefined));
const working = computed(() => reading.value || status.value === 'running');
useAnnouncements(
    () => last.value,
    () => working.value,
);

const composer = useTemplateRef('composer');
const focusComposer = () => composer.value?.focus();
onMounted(() => emit('composer', focusComposer));
onBeforeUnmount(() => emit('composer', null));
const { scrollToEnd } = useMessageScroller();

const line = computed(() => ({
    status: status.value,
    working: working.value,
    error: conversation.value.error,
    waiting: conversation.value.waiting,
    failure: conversation.value.failure,
    onRetry: retry,
}));
function retry() {
    const text = [...messages.value].reverse().find((message) => message.role === 'user');
    const part = text?.parts.find((each) => each.type === 'text');
    focusComposer();
    scrollToEnd();
    if (part?.type === 'text') void session.send(part.text);
}
function startOver() {
    focusComposer();
    restart();
}
function ask(text: string) {
    focusComposer();
    void session.send(text);
}
function send(text: string, context: ConversationMessageWrite['context']) {
    scrollToEnd();
    void session.send(text, context);
}
function answer(answers: ApprovalsWrite['answers']) {
    scrollToEnd();
    void session.answer(answers);
}
</script>

<template>
    <div class="flex min-h-0 flex-1 flex-col" data-halogen-assistant="">
        <Teleport v-if="tools && messages.length > 0" :to="tools">
            <NameTip :name="t('assistant.new')">
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-sm" :disabled="reading" v-bind="props" @click="startOver">
                        <component :is="children" />
                    </Button>
                </template>
                <SquarePenIcon aria-hidden="true" />
            </NameTip>
        </Teleport>
        <div class="flex min-h-0 flex-1 flex-col">
            <MessageScroller v-if="messages.length > 0">
                <MessageScrollerViewport :aria-label="t('assistant.messages')">
                    <MessageScrollerContent aria-live="off" class="p-4">
                        <MessageScrollerItem
                            v-for="(message, index) in messages"
                            :key="message.id"
                            :message-id="message.id"
                        >
                            <Message
                                :message="message"
                                :reading="reading && index === messages.length - 1"
                                :conversation="conversation.conversation?.id"
                                :conversations-url="conversationsUrl"
                                @answer="answer"
                            />
                        </MessageScrollerItem>
                        <MessageScrollerItem v-if="working && !showsProgress(last)" key="working">
                            <Trace>
                                <TraceLine status="running">
                                    <TraceIcon><Spinner /></TraceIcon>
                                    <TraceTitle>{{ t('assistant.state.working') }}</TraceTitle>
                                </TraceLine>
                            </Trace>
                        </MessageScrollerItem>
                        <MessageScrollerItem key="line"><StateLine v-bind="line" /></MessageScrollerItem>
                    </MessageScrollerContent>
                </MessageScrollerViewport>
            </MessageScroller>
            <template v-else>
                <AssistantStart v-if="!opening" @ask="ask" />
                <div class="px-4"><StateLine v-bind="line" /></div>
            </template>
        </div>
        <Composer ref="composer" :status="status" :reading="reading" @send="send" @stop="() => void session.stop()" />
    </div>
</template>
