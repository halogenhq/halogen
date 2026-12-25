<script module lang="ts">
    import { vi } from 'vitest';

    export const drawn = vi.fn();
</script>

<script lang="ts">
    import { useFormContext } from '@/lib/use-form-context';
    import { useFormSelector } from '@/lib/use-form-store.svelte';

    // A host's field that shows another field of its form.
    const form = useFormContext();
    const city = form && useFormSelector(form, ({ values }) => values.city);
    const shown = $derived.by(() => {
        drawn(city?.current);
        return String(city?.current);
    });
</script>

<button type="button" onclick={() => form?.set('postcode', '00000')}>{shown}</button>
