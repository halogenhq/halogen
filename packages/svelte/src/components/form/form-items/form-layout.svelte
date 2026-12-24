<script lang="ts">
    import type { LayoutComponent } from '@halogenhq/core';
    import { RangeField, type FormContext } from '@/components/form/form-field';
    import FieldsetLayout from '@/components/layouts/fieldset.svelte';
    import { FlexLayout } from '@/components/layouts/flex';
    import FormFusedGroup from './form-fused-group.svelte';
    import FormSection from './form-section.svelte';
    import FormTabs from './form-tabs.svelte';
    import FormWizard from './form-wizard.svelte';
    import FormItems from './items.svelte';
    import LaidOut from './laid-out.svelte';
    import OwnColumns from './own-columns.svelte';

    // A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own,
    // and those of a grid, a group, a fieldset or fused fields in their own.
    let { component, context }: { component: LayoutComponent; context: FormContext } = $props();
</script>

{#if component.component === 'Section'}
    <FormSection {component} {context} />
{:else if component.component === 'Grid' || component.component === 'Group'}
    <OwnColumns components={component.children} columns={component.columns} {context} />
{:else if component.component === 'Flex'}
    <FlexLayout {component} class="controls-fill">
        <FormItems
            components={component.children}
            columns={context.columns}
            fallback="full"
            {context}
            flex={component}
        />
    </FlexLayout>
{:else if component.component === 'Fieldset'}
    <FieldsetLayout {component}>
        <OwnColumns components={component.children} columns={component.columns} {context} />
    </FieldsetLayout>
{:else if component.component === 'FusedGroup'}
    <FormFusedGroup {component} {context} />
{:else if component.component === 'Tabs'}
    <FormTabs {component} {context} />
{:else if component.component === 'Wizard'}
    <FormWizard {component} {context} />
{:else if component.component === 'DateRangePicker'}
    <RangeField {component} {context} />
{:else}
    <!-- Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are. -->
    <LaidOut components={component.children} columns={component.columns} {context} />
{/if}
