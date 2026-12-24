<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const SharedZoneField = lazyPart(
        () => import('@/components/fields/date-time-picker/shared-zone-field.svelte'),
        'SharedZoneField',
    );
</script>

<script lang="ts">
    import type { DateTimePicker } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { FormContext } from './context';

    // The one zone of several date and time inputs, which hides once all of them do.
    let {
        id,
        inputs,
        context,
        class: className,
        style,
    }: { id: string; inputs: DateTimePicker[]; context: FormContext; class?: string; style?: string } = $props();
    const store = untrack(() => context.store);
    const values = useFormSelector(store, (form) => inputs.map(({ name }) => form.values[name]));
    const hidden = useFormSelector(store, () => inputs.every(({ name }) => store.getField(name).state.hidden));
</script>

<div hidden={hidden.current} class={className} {style}>
    <Suspense><SharedZoneField {id} {inputs} values={values.current} /></Suspense>
</div>
