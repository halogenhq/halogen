<script setup lang="ts">
import type { Step } from '@halogenhq/core';
import { announce } from '@ui-sdk/core';
import { Stepper, StepperItem, StepperList, StepperTrigger } from '@ui-sdk/vue/stepper';
import { computed, inject, ref, useTemplateRef, watch, type FunctionalComponent } from 'vue';
import FormActionsBar from '@/components/form/form-actions-bar.vue';
import { WizardActions } from '@/components/layouts/wizard-actions';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useFocusFirstError } from '@/lib/use-focus-first-error';
import { useQueryKey } from '@/lib/use-query-key';
import type { WizardProps } from './props';
import StepMark from './step-mark.vue';
import WizardButtons from './wizard-buttons.vue';

const { component, operation, steps, validate, validating, processing } = defineProps<WizardProps>();
defineSlots<{ step: (scope: { step: Step }) => unknown }>();
const t = useTranslator();
const phone = useIsBelow('sm');
const actions = inject(WizardActions, null);
const isLocal = !!actions?.local;

const keys = computed(() => steps.map(({ step }) => step.key));
const start = component.startStep && keys.value.includes(component.startStep) ? component.startStep : keys.value[0];
const own = ref(start);
const queried = isLocal ? undefined : useQueryKey('step', keys, { fallback: start });
const open = computed(() => {
    if (queried) return queried.open.value;
    return keys.value.includes(own.value) ? own.value : keys.value[0];
});
const setOpen = (key: string) => (queried ? queried.setOpen(key) : (own.value = key));
const index = computed(() => Math.max(0, keys.value.indexOf(open.value)));
const current = computed(() => steps[index.value]);

const skippable = (component.skippableOn ?? []).includes(operation);
const reached = ref(skippable ? steps.length - 1 : index.value);
// Whether "Next" waits for the server's check of the step, whose errors then take the focus as a save's do.
const checking = ref(false);
const body = useTemplateRef('body');
useFocusFirstError(
    body,
    () => checking.value && validating,
    () => current.value.errors > 0,
);
watch(
    () => validating,
    (isValidating) => {
        if (!isValidating) checking.value = false;
    },
);

// A step takes its fields with it, and the first and the last one a button of the footer, so the focus that one of
// them held goes to the step that opens.
watch(
    open,
    () => {
        if (document.activeElement === document.body) body.value?.focus();
    },
    { flush: 'post' },
);

watch(
    () => processing,
    (isProcessing) => {
        const failing = steps.findIndex(({ errors }) => errors > 0);
        if (!isProcessing && failing >= 0 && current.value.errors === 0) setOpen(keys.value[failing]);
    },
);

function go(to: number) {
    setOpen(keys.value[to]);
    reached.value = Math.max(reached.value, to);
    announce(t('forms.wizard.step', { current: to + 1, total: steps.length, label: steps[to].step.label }));
}

function next() {
    const { fields } = current.value;
    if (fields.length === 0) return go(index.value + 1);
    checking.value = true;
    validate(fields, () => go(index.value + 1));
}

const buttons = computed(() => ({
    isFirst: index.value === 0,
    isLast: index.value === steps.length - 1,
    validating,
    onBack: () => go(index.value - 1),
    onNext: next,
}));
const Submit: FunctionalComponent = () => actions?.submit(component.submitLabel ?? undefined) as never;
const Cancel: FunctionalComponent = () => actions?.cancel() as never;
const DOT = ' · ';
</script>

<template>
    <div class="flex flex-col gap-6">
        <nav :aria-label="t('forms.wizard.steps')">
            <p class="text-sm font-medium @2xl:hidden">
                {{ t('forms.wizard.progress', { current: index + 1, total: steps.length })
                }}<span class="text-muted-foreground">{{ DOT }}{{ current.step.label }}</span>
            </p>
            <!-- The steps align at their tops, and each connector at the marks' middle, so that a step's errors under its
            label never move the row. -->
            <Stepper :linear="false" :loop="false" :value="open" @value-change="(key) => go(keys.indexOf(key!))">
                <template #render="{ props }">
                    <StepperList v-bind="props" class="hidden items-start gap-3 @2xl:flex">
                        <template v-for="({ step, errors }, position) in steps" :key="step.key">
                            <li v-if="position > 0" aria-hidden="true" class="mt-4 h-px min-w-4 flex-1 bg-border" />
                            <StepperItem :value="step.key" :disabled="position > reached" class="min-w-0">
                                <StepperTrigger
                                    class="flex max-w-full min-w-0 items-center gap-2 rounded-md text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-disabled:cursor-default"
                                >
                                    <StepMark
                                        :step="step"
                                        :wizard="component"
                                        :position="position"
                                        :index="index"
                                        :errors="errors"
                                    />
                                    <span class="flex min-w-0 flex-col">
                                        <span
                                            :class="
                                                cn(
                                                    'truncate text-sm font-medium',
                                                    position > index && 'text-muted-foreground',
                                                )
                                            "
                                            >{{ step.label }}</span
                                        >
                                        <span v-if="step.description" class="truncate text-xs text-muted-foreground">{{
                                            step.description
                                        }}</span>
                                        <span v-if="errors > 0" class="text-xs text-destructive">{{
                                            t('forms.layouts.errors', { count: errors })
                                        }}</span>
                                    </span>
                                </StepperTrigger>
                            </StepperItem>
                        </template>
                    </StepperList>
                </template>
            </Stepper>
        </nav>
        <div :key="open" ref="body" role="group" :aria-label="current.step.label" tabindex="-1" class="outline-none">
            <slot name="step" :step="current.step" />
        </div>
        <!-- On a desk the bar would be a card in the form's own. -->
        <FormActionsBar v-if="actions?.footer === undefined" :sticky="phone">
            <WizardButtons v-bind="buttons" main-first><Submit /></WizardButtons>
            <Cancel />
        </FormActionsBar>
        <!-- The footer is in the same form, so Enter in a field still presses the wizard's button. -->
        <Teleport v-else-if="actions.footer" :to="actions.footer">
            <Cancel />
            <WizardButtons v-bind="buttons"><Submit /></WizardButtons>
        </Teleport>
    </div>
</template>
