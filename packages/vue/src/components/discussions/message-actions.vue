<script setup lang="ts">
import type { DiscussionMessage } from '@halogenhq/core';
import { ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// A message's actions, those that the server says the reader may take. A delete asks first, in their place.
const { message, canReply } = defineProps<{ message: DiscussionMessage; canReply: boolean }>();
const emit = defineEmits<{ reply: []; edit: []; delete: [] }>();
const t = useTranslator();
const confirming = ref(false);
</script>

<template>
    <div class="-ms-2 mt-1 flex flex-wrap gap-1">
        <template v-if="confirming">
            <span class="self-center text-xs text-muted-foreground">{{ t('discussions.delete_confirm') }}</span>
            <Button variant="destructive" size="xs" @click="() => emit('delete')">
                {{ t('discussions.delete') }}
            </Button>
            <Button variant="ghost" size="xs" @click="confirming = false">
                {{ t('discussions.composer.cancel') }}
            </Button>
        </template>
        <template v-else>
            <Button v-if="canReply" variant="ghost" size="xs" @click="() => emit('reply')">
                {{ t('discussions.reply') }}
            </Button>
            <Button v-if="message.canEdit" variant="ghost" size="xs" @click="() => emit('edit')">
                {{ t('discussions.edit') }}
            </Button>
            <Button v-if="message.canDelete" variant="ghost" size="xs" @click="confirming = true">
                {{ t('discussions.delete') }}
            </Button>
        </template>
    </div>
</template>
