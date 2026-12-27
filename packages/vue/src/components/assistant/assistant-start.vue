<script setup lang="ts">
import { ArrowRightIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

const emit = defineEmits<{ ask: [text: string] }>();
const t = useTranslator();
const panel = usePanel();
const assistant = computed(() => panel.value.assistant);
</script>

<template>
    <div class="flex flex-col gap-4 overflow-y-auto px-4 py-10">
        <p v-if="assistant?.description" class="text-muted-foreground">{{ assistant.description }}</p>
        <ul
            v-if="assistant?.suggestions && assistant.suggestions.length > 0"
            class="-mx-2.25 flex flex-col"
            :aria-label="t('assistant.suggestions')"
        >
            <li v-for="suggestion in assistant.suggestions" :key="suggestion">
                <Button
                    variant="ghost"
                    class="h-auto min-h-8 w-full justify-start py-1.5 text-start whitespace-normal"
                    @click="() => emit('ask', suggestion)"
                >
                    <ArrowRightIcon data-icon="inline-start" aria-hidden="true" class="rtl:rotate-180" />{{
                        suggestion
                    }}
                </Button>
            </li>
        </ul>
    </div>
</template>
