<script setup lang="ts">
import { focusMessage } from '@halogenhq/core/discussions';
import { nextTick, onMounted, useId, useTemplateRef } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// Asks in the place of the actions of the message of `id`.
const { id } = defineProps<{ id: string }>();
const emit = defineEmits<{ delete: []; cancel: [] }>();
const t = useTranslator();
const question = useId();
const group = useTemplateRef('group');
onMounted(() => group.value?.querySelector<HTMLElement>('[data-cancel]')?.focus());

async function cancel() {
    emit('cancel');
    await nextTick();
    focusMessage(id, 'delete');
}
</script>

<template>
    <div ref="group" role="group" :aria-labelledby="question" class="flex flex-wrap gap-1">
        <span :id="question" class="self-center text-xs text-muted-foreground">
            {{ t('discussions.delete_confirm') }}
        </span>
        <Button variant="destructive" size="xs" @click="() => emit('delete')">
            {{ t('discussions.delete') }}
        </Button>
        <Button variant="ghost" size="xs" data-cancel="" @click="cancel">
            {{ t('discussions.composer.cancel') }}
        </Button>
    </div>
</template>
