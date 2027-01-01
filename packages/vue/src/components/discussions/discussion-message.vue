<script setup lang="ts">
import type { DiscussionMessage } from '@halogenhq/core';
import DOMPurify from 'dompurify';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';
import AuthorAvatar from './author-avatar.vue';
import DeletedMessage from './deleted-message.vue';
import DiscussionAnswer from './discussion-answer.vue';
import MessageActions from './message-actions.vue';
import MessageLayout from './message-layout.vue';

// A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
// rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
// its place among its replies, without its text. One with an `answer` is the assistant's.
const {
    message,
    canReply = false,
    canAskAgain = false,
    hasActions = false,
    isMuted = undefined,
} = defineProps<{
    message: DiscussionMessage;
    canReply?: boolean;
    // Asks the assistant once more for an answer that failed.
    canAskAgain?: boolean;
    // Shows the message's actions, whose events its place answers.
    hasActions?: boolean;
    // Whether the reader muted the thread that the message starts, where its replies notify them.
    isMuted?: boolean;
}>();
const emit = defineEmits<{ reply: []; edit: []; delete: []; mute: []; askAgain: [] }>();
defineSlots<{
    // The message's editor, in place of its text while the reader edits it.
    editor?: () => unknown;
}>();

const t = useTranslator();
const html = computed(() => DOMPurify.sanitize(message.bodyHtml));
const name = computed(() =>
    message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user')),
);
// A panel may name its user with more in brackets, such as their role.
const parts = computed(() => /^(.*?)(\s*\([^()]*\))?$/s.exec(name.value)!);
</script>

<template>
    <DiscussionAnswer
        v-if="message.answer"
        :message="message"
        :answer="message.answer"
        :can-ask-again="canAskAgain"
        :has-actions="hasActions"
        @delete="emit('delete')"
        @ask-again="emit('askAgain')"
    />
    <MessageLayout v-else :label="name" :message="message">
        <template #avatar><AuthorAvatar :author="message.author" /></template>
        <template #heading
            ><span class="font-semibold">{{ parts[1] }}</span
            ><span class="text-muted-foreground">{{ parts[2] }}</span></template
        >
        <slot v-if="$slots.editor" name="editor" />
        <DeletedMessage v-else-if="message.deleted" />
        <!-- Rendered from Markdown and sanitized on the server, and sanitized again here. -->
        <div v-else class="rich-content text-sm wrap-anywhere" v-html="html" />
        <MessageActions
            v-if="!$slots.editor && hasActions && (!message.deleted || isMuted !== undefined)"
            :message="message"
            :can-reply="canReply && !message.deleted"
            :is-muted="isMuted"
            @reply="emit('reply')"
            @edit="emit('edit')"
            @delete="emit('delete')"
            @mute="emit('mute')"
        />
    </MessageLayout>
</template>
