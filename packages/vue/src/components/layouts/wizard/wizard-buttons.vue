<script setup lang="ts">
import { h } from 'vue';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { useTranslator } from '@/lib/i18n';

// The slot draws the form's own buttons, on the last step. A page's bar takes the main button first, and a modal's last.
defineProps<{ isFirst: boolean; isLast: boolean; validating: boolean; mainFirst?: boolean }>();
const emit = defineEmits<{ back: []; next: [] }>();
const t = useTranslator();

const Back = () =>
    h(Button, { type: 'button', variant: 'outline', onClick: () => emit('back') }, () => t('forms.wizard.back'));
</script>

<template>
    <Back v-if="!isFirst && !mainFirst" />
    <slot v-if="isLast" />
    <!-- The form's default button, so that Enter in a field goes to the next step rather than saving. -->
    <SubmitButton v-else :pending="validating" @click.prevent="emit('next')">
        {{ t('forms.wizard.next') }}
    </SubmitButton>
    <Back v-if="!isFirst && mainFirst" />
</template>
