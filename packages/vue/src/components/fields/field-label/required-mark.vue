<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';
import { ASTERISK, MARK } from './context';

// Assistive technology skips the asterisk and reads "required".
const t = useTranslator();
</script>

<template>
    <span aria-hidden="true" :class="MARK">{{ ASTERISK }}</span>
    <span class="sr-only">{{ t('forms.fields.required') }}</span>
</template>
