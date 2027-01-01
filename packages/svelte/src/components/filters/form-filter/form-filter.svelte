<script lang="ts">
    import { sameJson, type FilterValue } from '@halogenhq/core';
    import type { FormQueryFilter } from '@halogenhq/core/filters';
    import { untrack } from 'svelte';
    import type { FilterProps } from '@/components/filters/filter-select';
    import FilterForm from './filter-form.svelte';

    // A value that comes from elsewhere, as a chip that clears a field or Reset, starts the form again from it.
    let { onChange, ...props }: FilterProps<FormQueryFilter> = $props();

    // What the form last sent, which comes back from the list without starting the form again.
    let sent = untrack(() => props.value);
    let seen = sent;
    let version = $state(0);
    $effect.pre(() => {
        const incoming = props.value;
        const isKnown = sameJson(incoming, seen) || sameJson(incoming, sent);
        seen = incoming;
        if (isKnown) return;
        sent = incoming;
        untrack(() => (version += 1));
    });

    function send(next: FilterValue | undefined) {
        if (sameJson(next, sent)) return;
        sent = next;
        onChange(next);
    }
</script>

{#key version}<FilterForm {...props} onChange={send} />{/key}
