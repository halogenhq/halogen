<script setup lang="ts">
import type { LayoutComponent } from '@halogenhq/core';
import { RangeField, type FormContext } from '@/components/form/form-field';
import FieldsetLayout from '@/components/layouts/fieldset.vue';
import { FlexLayout } from '@/components/layouts/flex';
import FormFusedGroup from './form-fused-group.vue';
import FormSection from './form-section.vue';
import FormTabs from './form-tabs.vue';
import FormWizard from './form-wizard.vue';
import FormItems from './items.vue';
import LaidOut from './laid-out.vue';
import OwnColumns from './own-columns.vue';

// A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own, and
// those of a grid, a group, a fieldset or fused fields in their own.
defineProps<{ component: LayoutComponent; context: FormContext }>();
</script>

<template>
    <FormSection v-if="component.component === 'Section'" :component="component" :context="context" />
    <OwnColumns
        v-else-if="component.component === 'Grid' || component.component === 'Group'"
        :components="component.children"
        :columns="component.columns"
        :context="context"
    />
    <FlexLayout v-else-if="component.component === 'Flex'" :component="component" class="controls-fill">
        <FormItems
            :components="component.children"
            :columns="context.columns"
            fallback="full"
            :context="context"
            :flex="component"
        />
    </FlexLayout>
    <FieldsetLayout v-else-if="component.component === 'Fieldset'" :component="component">
        <OwnColumns :components="component.children" :columns="component.columns" :context="context" />
    </FieldsetLayout>
    <FormFusedGroup v-else-if="component.component === 'FusedGroup'" :component="component" :context="context" />
    <FormTabs v-else-if="component.component === 'Tabs'" :component="component" :context="context" />
    <FormWizard v-else-if="component.component === 'Wizard'" :component="component" :context="context" />
    <RangeField v-else-if="component.component === 'DateRangePicker'" :component="component" :context="context" />
    <!-- Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are. -->
    <LaidOut v-else :components="component.children" :columns="component.columns" :context="context" />
</template>
