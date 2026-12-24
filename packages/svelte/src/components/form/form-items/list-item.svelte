<script lang="ts">
    import { onPage } from '@halogenhq/core/form-control';
    import { untrack } from 'svelte';
    import { inGroup, ListField, type ListComponent } from '@/components/form/form-field';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import FieldBox from './field-box.svelte';
    import type { ItemProps } from './props';

    let { component, context, ...place }: ItemProps<ListComponent> = $props();
    const store = untrack(() => context.store);
    const field = useFormSelector(store, () => store.getField(component.name).state);
    const error = useFormSelector(store, (form): string | undefined => form.errors[component.name]);
    const shown = $derived(inGroup(onPage(component, context.operation, field.current.required), context));
</script>

<FieldBox {component} state={field.current} error={error.current} {context} {...place}>
    <ListField component={shown} state={field.current} error={error.current} {context} />
</FieldBox>
