<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { useTranslator } from '@/lib/i18n';

// The slot draws the form's own buttons, on the last step.
defineProps<{ isFirst: boolean; isLast: boolean; validating: boolean }>();
const emit = defineEmits<{ back: []; next: [] }>();
const t = useTranslator();
</script>

<template>
    <Button v-if="!isFirst" type="button" variant="outline" @click="emit('back')">{{ t('forms.wizard.back') }}</Button>
    <slot v-if="isLast" />
    <!-- The form's default button, so that Enter in a field goes to the next step rather than saving. -->
    <SubmitButton v-else :pending="validating" @click.prevent="emit('next')">
        {{ t('forms.wizard.next') }}
    </SubmitButton>
</template>
