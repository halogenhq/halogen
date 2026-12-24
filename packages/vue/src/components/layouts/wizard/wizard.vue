<script setup lang="ts">
import type { Step } from '@halogenhq/core';
import { useId } from 'vue';
import SteppedWizard from './stepped-wizard.vue';
import type { WizardProps } from './props';

// "Next" opens the next step once the server finds the step's fields valid. A step past those the user reached is
// `aria-disabled`, so that the arrows still reach it. The View page shows every step under one another as sections,
// apart by a hairline, since nothing there is filled in.
const props = defineProps<WizardProps>();
defineSlots<{ step: (scope: { step: Step }) => unknown }>();
const id = useId();
</script>

<template>
    <div v-if="operation === 'view'" class="flex flex-col divide-y divide-border">
        <section
            v-for="{ step } in steps"
            :key="step.key"
            :aria-labelledby="`${id}-${step.key}`"
            class="flex flex-col gap-6 py-6 first:pt-0 last:pb-0"
        >
            <div>
                <h2 :id="`${id}-${step.key}`" class="text-base font-medium">{{ step.label }}</h2>
                <p v-if="step.description" class="mt-0.5 text-sm text-muted-foreground">{{ step.description }}</p>
            </div>
            <slot name="step" :step="step" />
        </section>
    </div>
    <SteppedWizard v-else v-bind="props">
        <template #step="scope"><slot name="step" v-bind="scope" /></template>
    </SteppedWizard>
</template>
