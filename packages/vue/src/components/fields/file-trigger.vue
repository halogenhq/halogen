<script setup lang="ts">
import { FileInputTrigger } from '@ui-sdk/vue/file-input';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

const { label, replacing } = defineProps<{
    id: string;
    label: string;
    replacing?: boolean;
    invalid?: boolean;
    ariaDescribedBy?: string;
}>();
const emit = defineEmits<{ blur: [] }>();
const t = useTranslator();
const word = computed(() => t(replacing ? 'forms.fields.file_upload.replace' : 'forms.fields.file_upload.browse'));
</script>

<template>
    <FileInputTrigger
        :id="id"
        :aria-label="`${label}: ${word}`"
        :aria-invalid="invalid"
        :aria-describedby="ariaDescribedBy"
        @blur="emit('blur')"
    >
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
        {{ word }}
    </FileInputTrigger>
</template>
