<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';

defineProps<{ uploading: number; failure?: string }>();
const t = useTranslator();
</script>

<template>
    <p v-if="uploading > 0" role="status" class="text-sm text-muted-foreground">
        {{ t('forms.fields.editor.uploading') }}
    </p>
    <p v-if="failure" role="alert" class="text-sm text-destructive">{{ failure }}</p>
</template>
