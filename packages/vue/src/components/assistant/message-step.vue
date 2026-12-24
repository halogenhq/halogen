<script setup lang="ts">
import type { Action, ToolMessagePart } from '@halogenhq/core';
import { argumentRows, stepLine, toolCall } from '@halogenhq/core/assistant';
import { Link } from '@inertiajs/vue3';
import { CheckIcon, CircleSlashIcon, Undo2Icon, XIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, h, ref, useId, useTemplateRef, watch, type FunctionalComponent } from 'vue';
import Pairs from '@/components/assistant/pairs.vue';
import NotificationActions from '@/components/notification-actions.vue';
import Spinner from '@/components/patterns/spinner.vue';
import { TraceCollapsible, TraceCollapsibleContent, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import LineTrigger from './line-trigger.vue';
import StepJson from './step-json.vue';
import { useUndoIsOpen } from './use-undo-is-open';

// One line on what a call did, with the Undo of an action that offers one. Once the call ends, the line opens to the
// records that it read or wrote, its arguments as rows, then as JSON, and what the AI provider received.
const { part, running, conversation, conversationsUrl } = defineProps<{
    part: ToolMessagePart;
    // Whether the message's run still works. A call that it left behind works no more.
    running: boolean;
    conversation?: string;
    conversationsUrl: string;
}>();

const t = useTranslator();
const panel = usePanel();
const error = useId();
const trigger = useTemplateRef('trigger');
const sent = ref<string | null>(null);
// Undo leaves with its press, and comes back when the server failed and kept it.
const pressed = ref(false);

const output = computed(() => part.output);
const summary = computed(() => (output.value && 'summary' in output.value ? output.value : undefined));
const undo = computed(() => summary.value?.undo?.action);
const undoIsOpen = useUndoIsOpen(() => summary.value);
const actions = computed(
    () =>
        summary.value?.notification?.actions?.filter(
            (action) => action.name !== undo.value || (undoIsOpen.value && !pressed.value),
        ) ?? [],
);
// A done step says what it did, as "Read 8 posts", and a screen's own title heads its card below.
const text = computed(() => {
    const did =
        summary.value?.summary ||
        (output.value && 'screen' in output.value && t('assistant.did.showed')) ||
        part.title ||
        part.toolName;
    return stepLine(t, did, summary.value?.undone);
});
watch(
    () => summary.value?.undone,
    (undone, before) => {
        if (undone && !before) announce(text.value);
    },
);

const failed = computed(() => part.state === 'output-error');
const working = computed(
    () =>
        running &&
        (part.state === 'input-available' ||
            (part.state === 'approval-responded' && part.approval?.approved !== false)),
);
const icon = computed(() => {
    if (working.value) return Spinner;
    if (failed.value) return XIcon;
    if (part.state !== 'output-available') return CircleSlashIcon;
    return (summary.value?.undone?.restored ?? 0) > 0 ? Undo2Icon : CheckIcon;
});
const Line: FunctionalComponent = () =>
    h(TraceLine, { status: working.value ? 'running' : failed.value ? 'error' : undefined }, () => [
        h(TraceIcon, null, () => h(icon.value)),
        h(TraceTitle, { class: 'whitespace-normal' }, () => text.value),
    ]);

const rows = computed(() =>
    argumentRows(part.input).map(({ name, value }) => ({ name, label: name, value: value || t('values.empty') })),
);

function opened(open: boolean) {
    if (!open || sent.value !== null || !conversation) return;
    toolCall(conversationsUrl, conversation, part.toolCallId).then(
        (call) => (sent.value = JSON.stringify(call.result, null, 2)),
        () => {},
    );
}
function act(action: Action, _event: MouseEvent, run?: () => void) {
    // Its step takes the focus that Undo had.
    if (action.name === undo.value) {
        elementOf(trigger.value)?.focus();
        pressed.value = true;
    }
    run?.();
}
function refused(action: Action) {
    if (action.name === undo.value) pressed.value = false;
}
</script>

<template>
    <Line v-if="working" />
    <TraceCollapsible v-else @open-change="opened">
        <LineTrigger ref="trigger" :aria-describedby="failed ? error : undefined"><Line /></LineTrigger>
        <!-- The error describes the line rather than running on in its name. -->
        <span v-if="failed" :id="error" class="sr-only">{{ part.errorText }}</span>
        <div v-if="actions.length > 0" class="flex flex-wrap items-center gap-3 ps-6">
            <NotificationActions :actions="actions" :panel-path="panel.path" :on-action="act" :on-failure="refused" />
        </div>
        <TraceCollapsibleContent class="flex flex-col gap-3">
            <p v-if="part.errorText">{{ part.errorText }}</p>
            <ul v-if="summary?.records && summary.records.length > 0" class="flex flex-col">
                <!-- Each line is a target's height, since the links stack. -->
                <li
                    v-for="(record, index) in summary.records"
                    :key="index"
                    class="flex min-h-6 items-center pointer-coarse:min-h-11"
                >
                    <Link v-if="record.url" class="underline underline-offset-4" :href="record.url">{{
                        record.title
                    }}</Link>
                    <template v-else>{{ record.title }}</template>
                </li>
            </ul>
            <p v-if="output && 'suggestions' in output">
                {{ t('assistant.suggested', { count: output.suggestions.length }) }}
            </p>
            <Pairs v-if="rows.length > 0" :pairs="rows" />
            <StepJson :title="t('assistant.step.json')" :value="JSON.stringify(part.input, null, 2)" />
            <StepJson v-if="sent !== null" :title="t('assistant.step.sent')" :value="sent" />
        </TraceCollapsibleContent>
    </TraceCollapsible>
</template>
