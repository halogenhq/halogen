<script setup lang="ts">
import { FileInputTrigger } from '@ui-sdk/vue/file-input';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

defineProps<{ id: string; replacing?: boolean; invalid?: boolean; ariaDescribedBy?: string }>();
const emit = defineEmits<{ blur: [] }>();
const t = useTranslator();
</script>

<template>
    <FileInputTrigger :id="id" :aria-invalid="invalid" :aria-describedby="ariaDescribedBy" @blur="emit('blur')">
        <template #render="{ props, children }">
            <Button v-if="replacing" v-bind="props" type="button" variant="outline" size="sm">
                <component :is="children" />
            </Button>
            <!-- In a sentence, the zone's edge says that it's invalid, and a thin ring keeps off the words. -->
            <Button
                v-else
                v-bind="props"
                type="button"
                variant="link"
                class="h-auto p-0 underline focus-visible:ring-2 aria-invalid:border-transparent aria-invalid:not-focus-visible:ring-0"
            >
                <component :is="children" />
            </Button>
        </template>
        {{ t(replacing ? 'forms.fields.file_upload.replace' : 'forms.fields.file_upload.browse') }}
    </FileInputTrigger>
</template>
