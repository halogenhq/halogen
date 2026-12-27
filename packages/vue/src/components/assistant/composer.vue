<script setup lang="ts">
import type { ConversationMessageWrite, MessageStatus } from '@halogenhq/core';
import { MESSAGE_LIMIT } from '@halogenhq/core/assistant';
import {
    contextOfferId,
    contextOffers,
    isShared,
    shareContext,
    subscribeToContextOffers,
    takeQuestions,
} from '@halogenhq/core/assistant-context';
import { ArrowUpIcon, CheckIcon, SquareIcon } from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, useId, useTemplateRef } from 'vue';
import { Button } from '@/components/patterns/button';
import { FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
import { Toggle } from '@/components/ui/toggle';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useSnapshot } from '@/lib/use-snapshot';

// Enter sends, but never while an input method composes a letter, and Shift+Enter breaks the line. Escape gives the
// focus back to the page beside the panel, and over the page closes it. The chips say what goes with the message: the
// page's own reference, on until the user takes it off, and a selection or a form, off until the user turns it on.
const { status, reading } = defineProps<{ status?: MessageStatus; reading: boolean }>();
const emit = defineEmits<{ send: [text: string, context: ConversationMessageWrite['context']]; stop: [] }>();

const t = useTranslator();
const box = useTemplateRef('box');
const focus = () => elementOf(box.value)?.focus();
defineExpose({ focus });

const text = ref('');
let stopTaking: (() => void) | undefined;
onMounted(() => (stopTaking = takeQuestions((question) => (text.value = question))));
onUnmounted(() => stopTaking?.());
const tooLong = useId();
const offers = useSnapshot({ subscribe: subscribeToContextOffers, getSnapshot: contextOffers }, (all) =>
    all.map((offer) => ({ offer, id: contextOfferId(offer), isOn: isShared(offer) })),
);
const working = computed(() => reading || status === 'running');
const over = computed(() => text.value.length - MESSAGE_LIMIT);
const canSend = computed(() => text.value.trim() !== '' && over.value <= 0 && !working.value);

function send() {
    if (!canSend.value) return;
    const shared = offers.value.filter(({ isOn }) => isOn).flatMap(({ offer }) => offer.read() ?? []);
    emit('send', text.value, shared.slice(0, 10) as ConversationMessageWrite['context']);
    text.value = '';
}
function keys(event: KeyboardEvent) {
    const target = event.currentTarget as HTMLElement;
    if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
        event.preventDefault();
        send();
    } else if (event.key === 'Escape' && !target.closest('[role="dialog"]')) {
        event.preventDefault();
        document.getElementById('halogen-content')?.focus();
    }
}
</script>

<template>
    <form class="flex flex-col gap-2 border-t p-4" @submit.prevent="send">
        <div v-if="offers.length > 0" role="group" :aria-label="t('assistant.sharing')" class="flex flex-wrap gap-1">
            <Toggle
                v-for="{ offer, id, isOn } in offers"
                :key="id"
                size="sm"
                :variant="isOn ? 'default' : 'outline'"
                :pressed="isOn"
                @pressed-change="(pressed: boolean) => shareContext(offer, pressed)"
            >
                <CheckIcon v-if="isOn" aria-hidden="true" data-icon="inline-start" />{{ offer.label }}
            </Toggle>
        </div>
        <InputGroup>
            <InputGroupTextarea
                ref="box"
                :model-value="text"
                :aria-label="t('assistant.composer.label')"
                :placeholder="t('assistant.composer.placeholder')"
                enterkeyhint="send"
                :rows="1"
                class="max-h-40 min-h-11 py-3 pointer-coarse:min-h-14 pointer-coarse:py-4"
                :aria-invalid="over > 0 || undefined"
                :aria-describedby="over > 0 ? tooLong : undefined"
                @update:model-value="(next?: string) => (text = next ?? '')"
                @keydown="keys"
            />
            <InputGroupAddon align="inline-end" class="self-end pe-1.5 has-[>button]:me-0">
                <!-- Stop turns into Send as the answer ends, and keeps the focus. The registry fades a button by its
                native attribute, which stays off while it keeps the focus. -->
                <Button
                    :type="working ? 'button' : 'submit'"
                    size="icon"
                    :variant="working ? 'outline' : 'default'"
                    :class="working ? undefined : 'data-disabled:opacity-50'"
                    :aria-label="t(working ? 'assistant.stop' : 'assistant.send')"
                    :disabled="!working && !canSend"
                    :focusable-when-disabled="!working"
                    @click="() => (working ? emit('stop') : undefined)"
                >
                    <SquareIcon v-if="working" aria-hidden="true" />
                    <ArrowUpIcon v-else aria-hidden="true" />
                </Button>
            </InputGroupAddon>
        </InputGroup>
        <FieldError v-if="over > 0" :id="tooLong" :role="undefined">
            {{ t('assistant.too_long', { count: over }) }}
        </FieldError>
    </form>
</template>
