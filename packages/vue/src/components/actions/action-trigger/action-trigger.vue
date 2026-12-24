<script setup lang="ts">
import { computed, inject } from 'vue';
import { Tip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';
import { PopupContainer } from './context';
import DisabledTrigger from './disabled-trigger.vue';
import { drawTrigger, type ActionTriggerProps } from './draw';
import DrawnButton from './drawn-button.vue';
import DrawnContent from './drawn-content.vue';

const props = defineProps<ActionTriggerProps>();
const emit = defineEmits<{
    // The trigger is where the focus returns once the action's modal closes.
    run: [trigger: HTMLElement];
}>();

const isPanelUrl = useIsPanelUrl();
const t = useTranslator();
const popups = inject(PopupContainer, () => null);
const container = computed(() => popups() ?? undefined);
const trigger = computed(() => drawTrigger(props, t, isPanelUrl));
const button = computed(() => ({
    action: props.action,
    trigger: trigger.value,
    running: props.running,
    disabled: props.state.disabled === true,
}));
</script>

<template>
    <DisabledTrigger v-if="trigger.reason" :button="trigger.button" :reason="trigger.reason" :container="container">
        <DrawnContent :trigger="trigger" />
    </DisabledTrigger>
    <Tip v-else-if="trigger.tooltip" :text="trigger.tooltip" :container="container">
        <template #render="scope">
            <DrawnButton v-bind="{ ...scope.props, ...button }" @run="(element) => emit('run', element)" />
        </template>
    </Tip>
    <DrawnButton v-else v-bind="button" @run="(element) => emit('run', element)" />
</template>
