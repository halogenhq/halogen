<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A screen's parts bring the table's, the chart's and the record's code, which only a screen loads.
const ScreenOutput = lazyPart(() => import('@/components/screens/screen-output.vue'));
</script>

<script setup lang="ts">
import type { ToolMessagePart } from '@halogenhq/core';
import { computed, useTemplateRef } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { Trace } from '@/components/ui/trace';
import AnsweredLine from './answered-line.vue';
import MessageStep from './message-step.vue';

// Calls that follow each other, each under the user's answer to it, and the screen that the last one shows.
const { calls, running, conversation, conversationsUrl } = defineProps<{
    calls: ToolMessagePart[];
    running: boolean;
    conversation?: string;
    conversationsUrl: string;
}>();

const isAnswered = (call: ToolMessagePart) => call.approval?.approved !== undefined;
const lines = useTemplateRef<InstanceType<typeof AnsweredLine>[]>('lines');
defineExpose({
    // The line of the user's answer to `call`.
    answered: (call: string) => {
        const index = calls.filter(isAnswered).findIndex(({ toolCallId }) => toolCallId === call);
        return index < 0 ? null : (lines.value?.[index]?.element() ?? null);
    },
});

const shown = computed(() => {
    const call = calls.at(-1);
    return call?.output && 'screen' in call.output
        ? { view: call.output.screen, toolCall: call.toolCallId }
        : undefined;
});
</script>

<template>
    <Trace>
        <template v-for="call in calls" :key="call.toolCallId">
            <AnsweredLine v-if="isAnswered(call)" ref="lines" :approval="call.approval!" />
            <MessageStep
                :part="call"
                :running="running"
                :conversation="conversation"
                :conversations-url="conversationsUrl"
            />
        </template>
    </Trace>
    <PartSuspense v-if="conversation && shown">
        <ScreenOutput v-bind="shown" :conversation="conversation" />
    </PartSuspense>
</template>
