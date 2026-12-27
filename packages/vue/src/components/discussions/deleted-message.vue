<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';

const t = useTranslator();
</script>

<template>
    <p class="text-sm text-muted-foreground italic">{{ t('discussions.deleted') }}</p>
</template>
