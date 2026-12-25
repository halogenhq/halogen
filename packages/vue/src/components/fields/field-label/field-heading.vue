<script setup lang="ts">
import { colorClass, hintId, showsRequiredMark, type FieldBase } from '@halogenhq/core';
import { hasHint } from '@halogenhq/core/form-control';
import { computed, type HTMLAttributes } from 'vue';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { HintActions, useIsViewPage } from '@/components/fields/form-actions';
import Icon from '@/components/icon.vue';
import { useLiveFields } from '@/components/presence-avatars';
import { FieldLabel, FieldLegend } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { ASTERISK, MARK } from './context';
import LabelSlot from './label-slot.vue';
import LiveIndicators from './live-indicators.vue';
import NoteHtml from './note-html.vue';
import RequiredMark from './required-mark.vue';

const {
    component,
    id,
    legendId,
    class: className,
} = defineProps<{
    component: FieldBase;
    id: string;
    // Names a group of controls, such as a radio's, with a legend instead of a label. A legend stays its fieldset's
    // first child, so the hint follows it rather than sharing its row.
    legendId?: string;
    class?: HTMLAttributes['class'];
}>();

const viewing = useIsViewPage();
const live = useLiveFields();
const labelClass = computed(() => cn(component.hiddenLabel && 'sr-only', viewing.value && ENTRY_LABEL, className));
const isRequired = computed(() => showsRequiredMark(component));
const isLive = computed(() => !!live && (live.focusedOn(id).length > 0 || !!live.conflictOf(id)));
const hasSlots = computed(() => !!component.afterLabel?.length || isLive.value);
const hasNote = computed(() => hasHint(component) || !!component.hintActions?.length);

const ROW = 'flex min-h-5 flex-wrap items-center justify-between gap-x-2 gap-y-1';
// A fieldset colours nothing when it's invalid, where a field colours its label. The legend is no flex item, so its
// margin alone sets it as far over the control as a label's gap.
const LEGEND = 'mb-2 [[data-invalid=true]>&]:text-destructive';
const TIP =
    'inline-flex rounded-sm hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
</script>

<!-- The mark sits outside the label, so the control's name stays the label's words. The row is one label line high, so
that the controls of a row of fields start at one height, and a hint that doesn't fit beside the label wraps under it,
from its start, rather than over the control. -->
<template>
    <template v-if="legendId">
        <FieldLegend :id="legendId" variant="label" :class="cn(LEGEND, labelClass)" :data-field-control="id">
            {{ component.label }}<span v-if="isRequired" aria-hidden="true" :class="MARK">{{ ASTERISK }}</span>
        </FieldLegend>
        <span v-if="isRequired" class="sr-only"><RequiredMark /></span>
    </template>
    <FieldLabel
        v-else-if="component.hiddenLabel && !isRequired && !hasSlots && !hasNote"
        :for="id"
        :class="labelClass"
        :data-field-control="id"
        >{{ component.label }}</FieldLabel
    >
    <div
        v-if="legendId ? hasSlots || hasNote : !component.hiddenLabel || isRequired || hasSlots || hasNote"
        :class="ROW"
    >
        <span v-if="!legendId" class="flex items-center gap-2">
            <span class="flex items-baseline">
                <FieldLabel :for="id" :class="labelClass" :data-field-control="id">{{ component.label }}</FieldLabel>
                <RequiredMark v-if="isRequired" />
            </span>
            <span v-if="hasSlots" class="flex h-5 items-center gap-1.5">
                <template v-for="(content, index) in component.afterLabel" :key="index">
                    <LabelSlot v-if="content.type === 'text'" :content="content" />
                </template>
                <LiveIndicators v-if="live && isLive" :id="id" :live="live" :label="component.label" />
            </span>
        </span>
        <span v-else-if="hasSlots" class="flex h-5 items-center gap-1.5">
            <template v-for="(content, index) in component.afterLabel" :key="index">
                <LabelSlot v-if="content.type === 'text'" :content="content" />
            </template>
            <LiveIndicators v-if="live && isLive" :id="id" :live="live" :label="component.label" />
        </span>
        <span v-if="hasNote" class="flex min-h-5 flex-wrap items-center gap-x-2 gap-y-1">
            <span
                v-if="hasHint(component)"
                :id="hintId(id)"
                data-field-note=""
                :class="
                    cn(
                        'flex items-center gap-1 text-sm',
                        component.hintColor ? colorClass(component.hintColor, 'text') : 'text-muted-foreground',
                    )
                "
            >
                <Tooltip v-if="component.hintIcon && component.hintIconTooltip" toggleable type="label">
                    <TooltipTrigger :class="TIP">
                        <Icon :name="component.hintIcon" aria-hidden="true" class="size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent>{{ component.hintIconTooltip }}</TooltipContent>
                </Tooltip>
                <Icon v-else-if="component.hintIcon" :name="component.hintIcon" aria-hidden="true" class="size-3.5" />
                <NoteHtml v-if="component.hintHtml" :html="component.hintHtml" />
                <template v-else>{{ component.hint }}</template>
            </span>
            <HintActions :actions="component.hintActions" />
        </span>
    </div>
</template>
