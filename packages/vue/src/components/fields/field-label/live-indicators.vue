<script setup lang="ts">
import type { LiveFields } from '@halogenhq/core/realtime';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { PresenceAvatars } from '@/components/presence-avatars';
import { useTranslator } from '@/lib/i18n';

// `label` names the group. When another user saved a value that conflicts with the user's, a button opens the choice of
// the value to keep.
const { live, id } = defineProps<{ live: LiveFields; id: string; label: string }>();
const t = useTranslator();
const conflict = computed(() => live.conflictOf(id));
</script>

<template>
    <PresenceAvatars :members="live.focusedOn(id)" size="sm" :label="t('realtime.in_field', { label })" />
    <Button v-if="conflict" type="button" variant="outline" size="xs" @click="live.review">
        {{ t('realtime.saved_value', { name: conflict.by?.name ?? t('realtime.someone') }) }}
    </Button>
</template>
