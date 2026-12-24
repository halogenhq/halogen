<script setup lang="ts">
import type { Step, Wizard } from '@halogenhq/core';
import { CheckIcon } from '@lucide/vue';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A step that the user passed without errors shows the completed icon.
const { position, index, errors } = defineProps<{
    step: Step;
    wizard: Wizard;
    position: number;
    index: number;
    errors: number;
}>();
const t = useTranslator();
const completed = computed(() => position < index && errors === 0);
</script>

<template>
    <span
        :class="
            cn(
                'flex size-8 shrink-0 items-center justify-center rounded-full border text-sm font-medium tabular-nums [&_svg]:size-4',
                position === index && 'border-primary bg-primary text-primary-foreground',
                position < index && 'border-primary text-primary-text',
                position > index && 'text-muted-foreground',
                errors > 0 && 'border-destructive bg-transparent text-destructive',
            )
        "
    >
        <template v-if="completed">
            <Icon v-if="wizard.completedIcon" :name="wizard.completedIcon" aria-hidden="true" />
            <CheckIcon v-else aria-hidden="true" />
            <span class="sr-only">{{ t('forms.wizard.completed') }}</span>
        </template>
        <Icon v-else-if="step.icon" :name="step.icon" />
        <template v-else>{{ position + 1 }}</template>
    </span>
</template>
