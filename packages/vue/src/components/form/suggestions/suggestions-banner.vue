<script setup lang="ts">
import type { FormStore } from '@halogenhq/core';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';

// What the form waits for the user to accept: Accept all writes every value but where the user edited the field since
// its suggestion came.
const { store } = defineProps<{ store: FormStore }>();
const t = useTranslator();
const count = useFormSelector(store, (form) => Object.keys(form.suggestions).length);
</script>

<template>
    <Banner v-if="count > 0">
        {{ t('forms.suggestions.waiting', { count }) }}
        <template #actions>
            <Button type="button" size="sm" @click="store.acceptSuggestions()">
                {{ t('forms.suggestions.accept_all') }}
            </Button>
            <Button type="button" variant="outline" size="sm" @click="store.dismissSuggestions()">
                {{ t('forms.suggestions.dismiss_all') }}
            </Button>
        </template>
    </Banner>
</template>
