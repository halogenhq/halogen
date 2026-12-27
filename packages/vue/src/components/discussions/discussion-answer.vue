<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const AnswerText = lazyPart(() => import('@/components/entries/rich-text/answer-text.vue'));
</script>

<script setup lang="ts">
import type { DiscussionAnswer, DiscussionMessage } from '@halogenhq/core';
import { answerReads } from '@halogenhq/core/discussions';
import { MessageSquareTextIcon } from '@lucide/vue';
import { computed, ref } from 'vue';
import { Button } from '@/components/patterns/button';
import Spinner from '@/components/patterns/spinner.vue';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';
import ConfirmDelete from './confirm-delete.vue';
import DeletedMessage from './deleted-message.vue';
import MessageLayout from './message-layout.vue';

// An answer of the assistant's, with who asked for it and what it was made of. Whoever asked and the moderators stop one
// that runs. One that failed is its asker's alone, who tries again or removes it.
const {
    message,
    answer,
    canAskAgain = false,
    hasActions = false,
} = defineProps<{
    message: DiscussionMessage;
    answer: DiscussionAnswer;
    canAskAgain?: boolean;
    hasActions?: boolean;
}>();
const emit = defineEmits<{ delete: []; askAgain: [] }>();

const t = useTranslator();
const locale = useLocale();
const confirming = ref(false);
const name = computed(() => message.author?.name ?? t('discussions.former_user'));
const askedBy = computed(() =>
    message.isOwn ? t('discussions.assistant.asked_by_you') : t('discussions.assistant.asked_by', { name: name.value }),
);
const canDelete = computed(() => hasActions && message.canDelete);
</script>

<template>
    <MessageLayout :label="`${t('assistant.title')}, ${askedBy}`" :message="message">
        <template #avatar>
            <span class="flex size-8 shrink-0 items-center justify-center rounded-full border text-muted-foreground">
                <MessageSquareTextIcon aria-hidden="true" class="size-4" />
            </span>
        </template>
        <template #heading
            ><span class="font-semibold">{{ t('assistant.title') }}</span
            ><span class="text-muted-foreground">{{ `, ${askedBy}` }}</span></template
        >
        <DeletedMessage v-if="message.deleted" />
        <template v-else-if="answer.status === 'running'">
            <p class="flex items-center gap-2 text-sm text-muted-foreground">
                <Spinner />
                {{
                    message.isOwn
                        ? t('discussions.assistant.answering_you')
                        : t('discussions.assistant.answering', { name })
                }}
            </p>
            <div v-if="canDelete" class="-ms-2 mt-1 flex flex-wrap gap-1">
                <Button variant="ghost" size="xs" @click="() => emit('delete')">{{ t('assistant.stop') }}</Button>
            </div>
        </template>
        <template v-else-if="answer.status === 'failed'">
            <p class="text-sm">{{ t('discussions.assistant.failed') }}</p>
            <div class="-ms-2 mt-1 flex flex-wrap gap-1">
                <Button v-if="canAskAgain" variant="ghost" size="xs" @click="() => emit('askAgain')">
                    {{ t('assistant.try_again') }}
                </Button>
                <Button v-if="canDelete" variant="ghost" size="xs" @click="() => emit('delete')">
                    {{ t('discussions.assistant.remove') }}
                </Button>
            </div>
        </template>
        <template v-else>
            <div class="text-sm wrap-anywhere">
                <PartSuspense>
                    <AnswerText :source="message.body ?? ''" />
                    <template #fallback><p class="whitespace-pre-wrap">{{ message.body }}</p></template>
                </PartSuspense>
            </div>
            <p v-if="answer.read" class="mt-1 text-xs text-muted-foreground">
                {{ answerReads(answer.read, locale.language, t) }}
            </p>
            <div v-if="canDelete" class="-ms-2 mt-1 flex flex-wrap gap-1">
                <ConfirmDelete
                    v-if="confirming"
                    :id="message.id"
                    @delete="emit('delete')"
                    @cancel="confirming = false"
                />
                <Button v-else variant="ghost" size="xs" data-message-action="delete" @click="confirming = true">
                    {{ t('discussions.delete') }}
                </Button>
            </div>
        </template>
    </MessageLayout>
</template>
