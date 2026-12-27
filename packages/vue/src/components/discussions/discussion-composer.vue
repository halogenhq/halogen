<script setup lang="ts">
import { isBlankText, trim, type DiscussionAssistant, type DiscussionUser } from '@halogenhq/core';
import {
    assistantReads,
    mentionedKeys,
    mentionsAssistant,
    searchMentionUsers,
    withAssistant,
    withoutAssistant,
} from '@halogenhq/core/discussions';
import { ArrowUpIcon, MessageSquareTextIcon } from '@lucide/vue';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import {
    textFieldAdapter,
    TriggerMenu,
    type TextEditorAdapter,
    type TriggerDefinition,
} from '@ui-sdk/vue/trigger-menu';
import { computed, onMounted, ref, shallowRef, useId, useTemplateRef } from 'vue';
import MentionList from '@/components/patterns/mention-list.vue';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';

// No user has it as a key, whose text is a number or an identifier.
const ASSISTANT = '@assistant';

// `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
// sends. The box keeps the focus once the message is sent. With an `assistant`, a mention of it asks it, and the lines
// above the buttons say what it reads and who sees the answer before the message posts.
const {
    url,
    send,
    label,
    placeholder,
    submitLabel,
    canCancel = false,
    autofocus = false,
    assistant,
    error,
} = defineProps<{
    url: string;
    // Whether the server took the message.
    send: (
        body: string,
        mentions: Array<number | string>,
        picked: DiscussionUser[],
        asksAssistant: boolean,
    ) => Promise<boolean>;
    label: string;
    placeholder: string;
    submitLabel: string;
    canCancel?: boolean;
    autofocus?: boolean;
    assistant?: DiscussionAssistant & {
        // What one of the records is called.
        label: string;
        // Asks in the side panel, where the user alone reads the answer.
        onAskPrivately?: (question: string) => void;
    };
    // Why the server refused the message, whose text stays.
    error?: string;
}>();
const value = defineModel<string>({ required: true });
const emit = defineEmits<{ cancel: [] }>();

const t = useTranslator();
const locale = useLocale();
const name = computed(() => t('assistant.title'));
const about = useId();
const box = useTemplateRef('box');
const editor = shallowRef<TextEditorAdapter>();
const picked = shallowRef<DiscussionUser[]>([]);
const sending = ref(false);
// The users of the last search, by key, which a chosen item's value names.
const found = new Map<string, DiscussionUser>();

const textarea = () => elementOf(box.value) as HTMLTextAreaElement | null;
onMounted(() => {
    const element = textarea();
    if (!element) return;
    editor.value = textFieldAdapter(element);
    if (autofocus) element.focus();
});

const triggers = computed((): TriggerDefinition[] => [
    {
        char: '@',
        items: async (query, { signal }) => {
            const own =
                assistant && name.value.toLowerCase().startsWith(query.toLowerCase())
                    ? [{ value: ASSISTANT, label: name.value }]
                    : [];
            const users = await searchMentionUsers(url, query, signal);
            for (const user of users) found.set(String(user.id), user);
            return [...own, ...users.map((user) => ({ value: String(user.id), label: user.name }))];
        },
    },
]);
function pick(key: string) {
    const user = found.get(key);
    if (user) picked.value = [...picked.value, user];
}

const asks = computed(() => assistant !== undefined && mentionsAssistant(value.value, name.value, picked.value));
const isBusy = computed(() => asks.value && assistant?.isAnswering);
function toggleAssistant() {
    value.value = asks.value ? withoutAssistant(value.value, name.value) : withAssistant(value.value, name.value);
    textarea()?.focus();
}

async function submit() {
    const body = trim(value.value);
    if (!body || sending.value || isBusy.value) return;
    sending.value = true;
    try {
        if (await send(body, mentionedKeys(body, picked.value), picked.value, asks.value)) picked.value = [];
    } finally {
        sending.value = false;
        textarea()?.focus();
    }
}

function keyDown(event: KeyboardEvent) {
    // The menu takes Enter while it's open.
    if (!event.defaultPrevented && matchesShortcut(event, 'mod+enter')) {
        event.preventDefault();
        void submit();
    }
}
</script>

<template>
    <form @submit.prevent="submit">
        <InputGroup>
            <TriggerMenu :editor="editor" :triggers="triggers" :on-select="pick">
                <InputGroupTextarea
                    ref="box"
                    :model-value="value"
                    @update:model-value="(next?: string) => (value = next ?? '')"
                    :aria-label="label"
                    :placeholder="placeholder"
                    :rows="2"
                    class="max-h-48 min-h-12"
                    :aria-describedby="asks || error ? about : undefined"
                    @keydown="keyDown"
                />
                <MentionList
                    :label="t('discussions.mentions.label')"
                    :empty="t('discussions.mentions.empty')"
                    :apart="ASSISTANT"
                >
                    <template #icon><MessageSquareTextIcon aria-hidden="true" class="size-4" /></template>
                </MentionList>
            </TriggerMenu>
            <InputGroupAddon align="block-end" class="flex-wrap justify-end">
                <div
                    v-if="asks || error"
                    :id="about"
                    class="flex w-full flex-col gap-1 text-xs font-normal text-muted-foreground"
                >
                    <p v-if="error" role="alert" class="text-destructive">
                        {{ error }} {{ asks ? t('discussions.assistant.without', { name }) : '' }}
                    </p>
                    <p v-else-if="isBusy">{{ t('discussions.assistant.busy') }}</p>
                    <template v-else-if="assistant">
                        <p>{{ assistantReads(assistant, locale.language, t) }}</p>
                        <p>{{ t('discussions.assistant.seen_by', { label: assistant.label }) }}</p>
                    </template>
                </div>
                <InputGroupButton
                    v-if="assistant"
                    size="sm"
                    class="-ms-2 aria-pressed:bg-accent"
                    :aria-pressed="asks"
                    @click="toggleAssistant"
                >
                    <MessageSquareTextIcon aria-hidden="true" />
                    {{ t('assistant.ask') }}
                </InputGroupButton>
                <InputGroupButton
                    v-if="asks && assistant?.onAskPrivately"
                    size="sm"
                    @click="() => assistant!.onAskPrivately!(trim(withoutAssistant(value, name)))"
                >
                    {{ t('discussions.assistant.privately') }}
                </InputGroupButton>
                <span class="flex-1" />
                <InputGroupButton v-if="canCancel" size="sm" @click="() => emit('cancel')">
                    {{ t('discussions.composer.cancel') }}
                </InputGroupButton>
                <!-- The registry fades the whole group around a button that is disabled by its native attribute. -->
                <InputGroupButton
                    type="submit"
                    variant="default"
                    size="icon-sm"
                    class="data-disabled:opacity-50"
                    :aria-label="submitLabel"
                    :disabled="sending || isBusy || isBlankText(value)"
                    focusable-when-disabled
                >
                    <ArrowUpIcon aria-hidden="true" />
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    </form>
</template>
