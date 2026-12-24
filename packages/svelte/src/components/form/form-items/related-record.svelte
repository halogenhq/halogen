<script lang="ts">
    import type { RelatedLayout } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import { useItemContext } from '@/lib/use-item-context.svelte';
    import { useNestedStore } from '@/lib/use-nested-store.svelte';
    import FormLayout from './form-layout.svelte';

    // The layout's fields are the related record's, in a form of its own.
    let { component, context }: { component: RelatedLayout; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const own = useItemContext(
        () => context,
        useNestedStore(() => store.related(component.relationship.name)),
        () => {
            const path = `${component.relationship.name}.`;
            return { idPrefix: `${context.idPrefix ?? ''}${path}`, fieldPath: `${context.fieldPath ?? ''}${path}` };
        },
    );
</script>

<FormLayout {component} context={own.current} />
