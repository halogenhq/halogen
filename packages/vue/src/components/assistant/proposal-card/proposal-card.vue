<script setup lang="ts">
import { colorClass, type ApprovalsWrite, type ToolMessagePart } from '@halogenhq/core';
import { computed, ref, useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ProposalRecords from './proposal-records.vue';
import ProposalValues from './proposal-values.vue';

// The proposals of a step, which wait in the conversation, not in a modal, so that the page goes on working beside
// them. Their words are the server's: what each writes in a line, its records with the line that tells each apart, each
// field from its old value to the proposed one, the values that an action runs with, shown as text, and whether it can
// be undone. A proposal's Approve and Decline are described by its line, which tells them from another proposal's.
const { calls } = defineProps<{ calls: ToolMessagePart[] }>();
const emit = defineEmits<{ answer: [answers: ApprovalsWrite['answers']] }>();

const t = useTranslator();
const summaries = useId();
// The step goes on once each of its proposals is answered, so a call's own answer waits for the others', and all of
// them leave in one request.
const decided = ref<Record<string, boolean>>({});
const alone = computed(() => calls.length === 1);
const proposals = computed(() =>
    calls.flatMap(({ approval, toolCallId }, index) =>
        approval?.descriptor
            ? [{ key: toolCallId, id: approval.id, line: `${summaries}-${index}`, proposal: approval.descriptor }]
            : [],
    ),
);

function send(approved: (id: string) => boolean) {
    const [first, ...rest] = calls.map((call) => ({ id: call.approval!.id, approved: approved(call.approval!.id) }));
    emit('answer', [first, ...rest]);
}
function decide(id: string, approved: boolean) {
    decided.value[id] = approved;
    if (calls.every((call) => decided.value[call.approval!.id] !== undefined)) {
        send((answered) => decided.value[answered]);
    }
}
</script>

<template>
    <section :aria-label="t('assistant.proposal.heading')" class="p-px">
        <Card size="sm">
            <CardContent v-for="{ key, id, line, proposal } in proposals" :key="key" class="flex flex-col gap-2">
                <p
                    :id="line"
                    :class="cn('font-semibold', proposal.destructive && colorClass('danger', 'text'))"
                    v-text="proposal.summary"
                />
                <ProposalRecords :proposal="proposal" />
                <ProposalValues :proposal="proposal" />
                <p v-if="proposal.undoable !== undefined" class="text-muted-foreground">
                    {{ t(proposal.undoable ? 'assistant.proposal.undoable' : 'assistant.proposal.not_undoable') }}
                </p>
                <div v-if="!alone" class="flex gap-2">
                    <Button
                        v-for="approved in [true, false]"
                        :key="String(approved)"
                        size="sm"
                        :variant="decided[id] === approved ? 'default' : 'outline'"
                        :aria-pressed="decided[id] === approved"
                        :aria-describedby="line"
                        @click="() => decide(id, approved)"
                    >
                        {{ t(approved ? 'assistant.proposal.approve' : 'assistant.proposal.decline') }}
                    </Button>
                </div>
            </CardContent>
            <CardContent class="flex gap-2">
                <Button
                    size="sm"
                    :aria-describedby="alone ? `${summaries}-0` : undefined"
                    @click="() => send(() => true)"
                >
                    {{ t(alone ? 'assistant.proposal.approve' : 'assistant.proposal.approve_all') }}
                </Button>
                <Button
                    size="sm"
                    variant="outline"
                    :aria-describedby="alone ? `${summaries}-0` : undefined"
                    @click="() => send(() => false)"
                >
                    {{ t(alone ? 'assistant.proposal.decline' : 'assistant.proposal.decline_all') }}
                </Button>
            </CardContent>
        </Card>
    </section>
</template>
