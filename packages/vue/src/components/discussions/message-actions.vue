<script setup lang="ts">
import type { DiscussionMessage } from '@halogenhq/core';
import { ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import ConfirmDelete from './confirm-delete.vue';

// A message's actions, those that the server says the reader may take. A delete asks first, in their place.
const {
    message,
    canReply,
    isMuted = undefined,
} = defineProps<{
    message: DiscussionMessage;
    canReply: boolean;
    // Whether the reader muted the thread that the message starts, where its replies notify them.
    isMuted?: boolean;
}>();
const emit = defineEmits<{ reply: []; edit: []; delete: []; mute: [] }>();
const t = useTranslator();
const confirming = ref(false);
</script>

<template>
    <div class="-ms-2 mt-1 flex flex-wrap gap-1">
        <ConfirmDelete v-if="confirming" :id="message.id" @delete="emit('delete')" @cancel="confirming = false" />
        <template v-else>
            <Button v-if="canReply" variant="ghost" size="xs" data-message-action="reply" @click="() => emit('reply')">
                {{ t('discussions.reply') }}
            </Button>
            <Button
                v-if="message.canEdit"
                variant="ghost"
                size="xs"
                data-message-action="edit"
                @click="() => emit('edit')"
            >
                {{ t('discussions.edit') }}
            </Button>
            <Button
                v-if="isMuted !== undefined"
                variant="ghost"
                size="xs"
                data-message-action="mute"
                @click="() => emit('mute')"
            >
                {{ t(isMuted ? 'discussions.unmute' : 'discussions.mute') }}
            </Button>
            <Button
                v-if="message.canDelete"
                variant="ghost"
                size="xs"
                data-message-action="delete"
                @click="confirming = true"
            >
                {{ t('discussions.delete') }}
            </Button>
        </template>
    </div>
</template>
