<script setup lang="ts">
import type { DiscussionMessage } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import DOMPurify from 'dompurify';
import { computed } from 'vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import AuthorAvatar from './author-avatar.vue';
import MessageActions from './message-actions.vue';

// A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
// rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
// its place among its replies, without its text.
const {
    message,
    canReply = false,
    hasActions = false,
} = defineProps<{
    message: DiscussionMessage;
    canReply?: boolean;
    // Shows the message's actions, whose events its place answers.
    hasActions?: boolean;
}>();
const emit = defineEmits<{ reply: []; edit: []; delete: [] }>();
defineSlots<{
    // The message's editor, in place of its text while the reader edits it.
    editor?: () => unknown;
}>();

const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const date = computed(() =>
    formatDate(message.createdAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
);
const html = computed(() => DOMPurify.sanitize(message.bodyHtml));
const name = computed(() =>
    message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user')),
);
// A panel may name its user with more in brackets, such as their role.
const parts = computed(() => /^(.*?)(\s*\([^()]*\))?$/s.exec(name.value)!);
</script>

<template>
    <article class="flex gap-3" :aria-label="name">
        <AuthorAvatar :author="message.author" />
        <div class="min-w-0 flex-1">
            <p class="flex flex-wrap items-baseline gap-x-2 text-sm">
                <span
                    ><span class="font-semibold">{{ parts[1] }}</span
                    ><span class="text-muted-foreground">{{ parts[2] }}</span></span
                >
                <time
                    v-if="date"
                    :datetime="date.machine"
                    :title="date.full"
                    class="text-xs text-muted-foreground"
                    data-allow-mismatch
                    >{{ date.text }}</time
                >
                <span v-if="message.editedAt && !message.deleted" class="text-xs text-muted-foreground"
                    >({{ t('discussions.edited') }})</span
                >
            </p>
            <slot v-if="$slots.editor" name="editor" />
            <p v-else-if="message.deleted" class="text-sm text-muted-foreground italic">
                {{ t('discussions.deleted') }}
            </p>
            <!-- Rendered from Markdown and sanitized on the server, and sanitized again here. -->
            <div v-else class="rich-content text-sm wrap-anywhere" v-html="html" />
            <MessageActions
                v-if="!$slots.editor && !message.deleted && hasActions"
                :message="message"
                :can-reply="canReply"
                @reply="emit('reply')"
                @edit="emit('edit')"
                @delete="emit('delete')"
            />
        </div>
    </article>
</template>
