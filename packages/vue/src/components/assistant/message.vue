<script setup lang="ts">
import type { ApprovalsWrite, ConversationMessage, ToolMessagePart } from '@halogenhq/core';
import { blocksOf } from '@halogenhq/core/assistant';
import { computed, useTemplateRef, watch } from 'vue';
import { ProposalCard } from '@/components/assistant/proposal-card';
import { Bubble, BubbleContent } from '@/components/ui/bubble';
import { Message as MessageRow, MessageContent } from '@/components/ui/message';
import { useTranslator } from '@/lib/i18n';
import AnswerText from './answer-text.vue';
import MessageSteps from './message-steps.vue';

// A message under a heading of its own: the user's text as typed, or the assistant's text as Markdown, a line for each
// call, and one card for the proposals that wait. The card goes once it is answered, and the line that takes its place
// takes the focus that nothing else holds, again as the run's stream draws the message anew, until the stream ends.
const {
    message,
    reading = false,
    conversation,
    conversationsUrl,
} = defineProps<{
    message: ConversationMessage;
    // Whether its stream is being read, so that its text still grows.
    reading?: boolean;
    conversation?: string;
    conversationsUrl: string;
}>();
const emit = defineEmits<{ answer: [answers: ApprovalsWrite['answers']] }>();

const t = useTranslator();
const blocks = computed(() => blocksOf(message));
const waiting = computed(() =>
    message.parts.filter(
        (part): part is ToolMessagePart => part.type === 'dynamic-tool' && part.state === 'approval-requested',
    ),
);
const running = computed(() => reading || message.metadata.status === 'running');
// A provider may end a step with no text and no call, as on a refusal that it drops, which would otherwise show nothing.
const isEmpty = computed(
    () => message.metadata.status === 'completed' && blocks.value.length === 0 && waiting.value.length === 0,
);

const steps = useTemplateRef<InstanceType<typeof MessageSteps>[]>('steps');
let answered: string | null = null;
function answer(answers: ApprovalsWrite['answers']) {
    answered = waiting.value[0].toolCallId;
    emit('answer', answers);
}
watch(
    [() => message, () => reading],
    () => {
        const call = answered;
        if (!reading) answered = null;
        if (call === null) return;
        const line = steps.value?.map((run) => run.answered(call)).find((found) => found !== null);
        const focused = document.activeElement;
        if (line && (!focused || focused.contains(line))) line.focus();
    },
    { flush: 'post' },
);
</script>

<template>
    <MessageRow v-if="message.role === 'user'" align="end" role="article">
        <MessageContent>
            <h3 class="sr-only">{{ t('assistant.you') }}</h3>
            <template v-for="(block, index) in blocks" :key="index">
                <Bubble v-if="block.type === 'text'" align="end" variant="muted">
                    <BubbleContent class="whitespace-pre-wrap">{{ block.text }}</BubbleContent>
                </Bubble>
            </template>
        </MessageContent>
    </MessageRow>
    <MessageRow v-else role="article">
        <MessageContent class="gap-4">
            <h3 class="sr-only">{{ t('assistant.title') }}</h3>
            <template v-for="(block, index) in blocks" :key="index">
                <!-- Drawing Markdown reads the whole text, so drawing it as each word comes costs more the longer the
                answer grows, and a long one holds the page. The text shows as it comes, and as Markdown once it ends. -->
                <p
                    v-if="block.type === 'text' && reading && block.streaming"
                    class="whitespace-pre-wrap"
                    v-text="block.text"
                />
                <AnswerText v-else-if="block.type === 'text'" :text="block.text" />
                <MessageSteps
                    v-else
                    ref="steps"
                    :calls="block.calls"
                    :running="running"
                    :conversation="conversation"
                    :conversations-url="conversationsUrl"
                />
            </template>
            <ProposalCard v-if="waiting.length > 0" :calls="waiting" @answer="answer" />
            <p v-if="isEmpty" class="text-muted-foreground">{{ t('assistant.no_answer') }}</p>
        </MessageContent>
    </MessageRow>
</template>
