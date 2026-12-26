<script lang="ts">
    import { untrack } from 'svelte';
    import { GridLayout } from '@/components/fields/grid';
    import type { FormContext } from '@/components/form/form-field';
    import { useFocusFirstError } from '@/lib/use-focus-first-error.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import FormCards from './form-cards.svelte';
    import FormItems from './items.svelte';
    import { useAutofocus } from './use-autofocus.svelte';

    let {
        context,
        fillsPage,
        autofocus,
        row,
    }: { context: FormContext; fillsPage?: boolean; autofocus?: string; row?: boolean } = $props();
    const store = untrack(() => context.store);
    const components = useFormSelector(store, (form) => form.components);
    // The form's own save moves no focus, since the user goes on typing.
    const submitting = useFormSelector(store, (form) => form.processing && form.autosave !== 'saving');
    const failed = useFormSelector(store, (form) => Object.keys(form.errors).length > 0);
    const focused = useFormSelector(store, (form) => form.fields.find((field) => field.autofocus)?.name);
    let fields: HTMLElement | null = null;
    useFocusFirstError(
        () => fields,
        () => submitting.current,
        () => failed.current,
    );
    useAutofocus(() => (context.operation === 'view' ? undefined : (autofocus ?? focused.current)));

    function holdFields(element: HTMLElement) {
        fields = element;
        return () => (fields = null);
    }
</script>

{#if row}
    <div
        {@attach holdFields}
        data-halogen-form=""
        data-operation={context.operation}
        class="flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2"
    >
        <FormItems components={components.current} columns={context.columns} fallback="full" {context} wraps />
    </div>
{:else}
    <GridLayout {@attach holdFields} columns={context.columns} data-halogen-form="" data-operation={context.operation}>
        {#if fillsPage}
            <FormCards components={components.current} {context} />
        {:else}
            <FormItems components={components.current} columns={context.columns} fallback="full" {context} />
        {/if}
    </GridLayout>
{/if}
