<script setup lang="ts">
import type { PresenceMember } from '@halogenhq/core';
import { useTranslator } from '@/lib/i18n';
import PresenceAvatars from './presence-avatars.vue';

const { members } = defineProps<{ members: PresenceMember[] }>();
const t = useTranslator();
</script>

<template>
    <div v-if="members.length > 0" class="flex items-center gap-2 text-sm text-muted-foreground">
        <PresenceAvatars :members="members" :label="t('realtime.also_here')" />
        <span>{{ t('realtime.also_here') }}</span>
    </div>
</template>
