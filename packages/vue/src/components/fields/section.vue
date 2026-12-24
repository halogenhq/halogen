<script lang="ts">
import { slug } from '@halogenhq/core';

// The anchor of a section, which the form's table of contents links to.
export function sectionId(heading: string) {
    return `section-${slug(heading)}`;
}
</script>

<script setup lang="ts">
import { readJson, writeJson, type EntryAction, type FormAction, type Section } from '@halogenhq/core';
import { computed, useTemplateRef, watch, type ComponentPublicInstance } from 'vue';
import { ActionsRow } from '@/components/fields/form-actions';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import { Section as SectionPattern } from '@/components/patterns/section';
import StatusBadge from '@/components/patterns/status-badge.vue';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useBrowserState } from '@/lib/use-hydrated';
import { useOpenOnInvalid } from '@/lib/use-open-on-invalid';
import { useRememberedKey } from '@/lib/use-query-key';

// A schema's section as the section pattern draws it. It opens as the user last left it when it keeps its state, and
// expands when one of its fields has an error or fails the browser's validation.
const { component, invalid } = defineProps<{
    component: Section;
    // Whether one of the section's fields has an error, which expands a collapsed section.
    invalid: boolean;
    // Whether it saves its fields alone, which its `saveSection` footer action does on an edit page.
    saves?: boolean;
    // Whether a save runs, which disables the section's own.
    saving?: boolean;
    // Whether the section is inside another card, which then draws it flat, its title one level down.
    nested?: boolean;
    // Of what the section lists, beside its heading.
    count?: number;
}>();
const emit = defineEmits<{ save: [] }>();
const slots = defineSlots<{
    default?: () => unknown;
    // A record action of an infolist section's header on the record, which only a record's View page runs.
    recordAction?: (scope: { action: EntryAction }) => unknown;
}>();
const t = useTranslator();

const remembered = useRememberedKey(component.persistCollapsed ? `section:${sectionId(component.heading)}` : null);
const open = useBrowserState(
    () => !component.collapsed || invalid,
    () => {
        const stored = remembered.value && readJson(remembered.value, 'text');
        return (stored ? stored === 'open' : !component.collapsed) || invalid;
    },
);
watch(
    () => invalid,
    (isInvalid) => {
        if (isInvalid) open.value = true;
    },
);

function toggle(next: boolean) {
    open.value = next;
    if (remembered.value) writeJson(remembered.value, next ? 'open' : 'collapsed', 'text');
}

const root = useTemplateRef<ComponentPublicInstance>('root');
useOpenOnInvalid(
    () => elementOf(root.value),
    () => {
        if (!component.collapsible || open.value) return false;
        return (open.value = true);
    },
);

const footerActions = computed(() =>
    (component.footerActions ?? []).filter((action): action is FormAction => action !== 'saveSection'),
);
const isSaved = (saves: boolean) => saves && !!component.footerActions?.includes('saveSection');
const formActions = computed(() =>
    (component.headerActions ?? []).filter((action): action is FormAction => !('action' in action)),
);
const recordActions = computed(() =>
    slots.recordAction
        ? (component.headerActions ?? []).filter((action): action is EntryAction => 'action' in action)
        : [],
);
</script>

<template>
    <SectionPattern
        :id="sectionId(component.heading)"
        ref="root"
        :heading-level="nested ? 3 : 2"
        :description="component.description ?? undefined"
        :variant="nested ? 'flat' : component.compact ? 'compact' : 'card'"
        :secondary="component.secondary"
        :aside="component.aside"
        :collapsible="component.collapsible"
        :open="open"
        @update:open="toggle"
    >
        <template #title
            >{{ component.heading
            }}<template v-if="count !== undefined">{{ ' ' }}<StatusBadge>{{ count }}</StatusBadge></template></template
        >
        <template v-if="component.icon" #icon>
            <Icon :name="component.icon" aria-hidden="true" class="size-4 shrink-0" />
        </template>
        <template v-if="formActions.length > 0 || recordActions.length > 0" #actions>
            <ActionsRow v-if="formActions.length > 0" :actions="formActions" />
            <template v-for="action in recordActions" :key="action.action.name">
                <slot name="recordAction" :action="action" />
            </template>
        </template>
        <template v-if="isSaved(saves) || footerActions.length > 0" #footer>
            <Button v-if="isSaved(saves)" type="button" variant="outline" :disabled="saving" @click="emit('save')">
                {{ t('forms.layouts.section.save') }}
            </Button>
            <ActionsRow :actions="footerActions" />
        </template>
        <slot />
    </SectionPattern>
</template>
