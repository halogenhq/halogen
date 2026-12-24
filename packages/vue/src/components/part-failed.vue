<script setup lang="ts">
import FailedNotice from '@/components/failed-notice.vue';
import { useTranslator } from '@/lib/i18n';

defineEmits<{ retry: [] }>();
const t = useTranslator();
</script>

<template>
    <FailedNotice @retry="$emit('retry')">{{ t('errors.descriptions.part_failed') }}</FailedNotice>
</template>
