<script setup lang="ts">
import type { ToolApproval } from '@halogenhq/core';
import { namesItsRecord } from '@halogenhq/core/assistant';
import { UserRoundCheckIcon, UserRoundXIcon } from '@lucide/vue';
import { computed, h, useTemplateRef, type FunctionalComponent } from 'vue';
import { ProposalRecords } from '@/components/assistant/proposal-card';
import { TraceCollapsible, TraceCollapsibleContent, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import LineTrigger from './line-trigger.vue';

// The user's answer to a proposal, which stays as one line once its card goes, and opens to the records that it named.
const { approval } = defineProps<{ approval: ToolApproval }>();

const t = useTranslator();
const proposal = computed(() => approval.descriptor);
const opens = computed(() => {
    const shown = proposal.value;
    return !!shown && shown.records.length > 0 && (!namesItsRecord(shown) || !!shown.records[0].description);
});
const line = useTemplateRef('line');
defineExpose({ element: () => elementOf(line.value) });

const Words: FunctionalComponent = () => [
    h(TraceIcon, null, () => h(approval.approved ? UserRoundCheckIcon : UserRoundXIcon)),
    h(TraceTitle, { class: 'whitespace-normal' }, () =>
        t(approval.approved ? 'assistant.proposal.approved' : 'assistant.proposal.declined', {
            proposal: proposal.value!.summary,
        }),
    ),
];
</script>

<template>
    <template v-if="proposal">
        <TraceCollapsible v-if="opens">
            <LineTrigger ref="line">
                <TraceLine><Words /></TraceLine>
            </LineTrigger>
            <TraceCollapsibleContent><ProposalRecords :proposal="proposal" /></TraceCollapsibleContent>
        </TraceCollapsible>
        <TraceLine v-else ref="line" :tabindex="-1" class="outline-none"><Words /></TraceLine>
    </template>
</template>
