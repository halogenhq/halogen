<script setup lang="ts">
import type { RecordChange } from '@halogenhq/core/realtime';
import { computed } from 'vue';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// Shows where another user's save changed a field that the user changed too, or once they deleted the record. A save
// that conflicts with nothing is in the form already, and says nothing.
const { change, conflicts } = defineProps<{ change: RecordChange | null; conflicts: number }>();
const emit = defineEmits<{ review: [] }>();
const t = useTranslator();
const name = computed(() => change?.by?.name ?? t('realtime.someone'));
</script>

<template>
    <Banner v-if="change?.deleted" tone="danger">{{ t('realtime.deleted_by', { name }) }}</Banner>
    <Banner v-else-if="change && conflicts > 0" tone="warning">
        <template #actions>
            <Button type="button" variant="outline" size="sm" @click="emit('review')">
                {{ t('realtime.review_changes') }}
            </Button>
        </template>
        {{ t('realtime.saved_by', { name }) }}
    </Banner>
</template>
