<script setup lang="ts">
import type { FormField, FormStore } from '@halogenhq/core';
import { Button } from '@/components/patterns/button';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';
import SuggestedValue from './suggested-value.vue';

// The value that the assistant suggests for the field, under it, until the user accepts or dismisses it.
const { store, component } = defineProps<{ store: FormStore; component: FormField; id: string }>();
const t = useTranslator();
const suggestion = useFormSelector(store, (_, shown) => shown.getField(component.name).suggestion);
</script>

<template>
    <Alert v-if="suggestion" :id="`${id}-suggestion`" role="note" data-halogen-suggestion="" class="mt-2 gap-2">
        <AlertDescription>{{ t('forms.suggestion.label') }}</AlertDescription>
        <SuggestedValue :component="component" :value="suggestion.value" />
        <div class="flex gap-2">
            <Button type="button" size="sm" @click="store.acceptSuggestion(component.name)">
                {{ t('forms.suggestion.accept') }}
            </Button>
            <Button type="button" variant="outline" size="sm" @click="store.dismissSuggestion(component.name)">
                {{ t('forms.suggestion.dismiss') }}
            </Button>
        </div>
    </Alert>
</template>
