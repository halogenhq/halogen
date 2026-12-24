<script setup lang="ts">
import { isBlankText, trim, type DiscussionUser } from '@halogenhq/core';
import { mentionedKeys, searchMentionUsers } from '@halogenhq/core/discussions';
import { ArrowUpIcon } from '@lucide/vue';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import {
    textFieldAdapter,
    TriggerMenu,
    type TextEditorAdapter,
    type TriggerDefinition,
} from '@ui-sdk/vue/trigger-menu';
import { computed, onMounted, ref, shallowRef, useTemplateRef } from 'vue';
import MentionList from '@/components/patterns/mention-list.vue';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
// sends. The box keeps the focus once the message is sent.
const {
    url,
    send,
    label,
    placeholder,
    submitLabel,
    canCancel = false,
    autofocus = false,
} = defineProps<{
    url: string;
    // Whether the server took the message.
    send: (body: string, mentions: Array<number | string>, picked: DiscussionUser[]) => Promise<boolean>;
    label: string;
    placeholder: string;
    submitLabel: string;
    canCancel?: boolean;
    autofocus?: boolean;
}>();
const value = defineModel<string>({ required: true });
const emit = defineEmits<{ cancel: [] }>();

const t = useTranslator();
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
            const users = await searchMentionUsers(url, query, signal);
            for (const user of users) found.set(String(user.id), user);
            return users.map((user) => ({ value: String(user.id), label: user.name }));
        },
    },
]);
function pick(key: string) {
    const user = found.get(key);
    if (user) picked.value = [...picked.value, user];
}

async function submit() {
    const body = trim(value.value);
    if (!body || sending.value) return;
    sending.value = true;
    try {
        if (await send(body, mentionedKeys(body, picked.value), picked.value)) picked.value = [];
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
                    @keydown="keyDown"
                />
                <MentionList :label="t('discussions.mentions.label')" :empty="t('discussions.mentions.empty')" />
            </TriggerMenu>
            <InputGroupAddon align="block-end" class="justify-end">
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
                    :disabled="sending || isBlankText(value)"
                    focusable-when-disabled
                >
                    <ArrowUpIcon aria-hidden="true" />
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    </form>
</template>
