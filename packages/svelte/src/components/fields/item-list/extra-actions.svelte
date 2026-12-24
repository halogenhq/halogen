<script lang="ts">
    import type { FormAction, FormStore } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import FormActionTrigger from '@/components/fields/form-action-trigger.svelte';
    import { useShownActions } from '@/components/fields/form-actions';

    // They run on the item.
    let { actions, item }: { actions: FormAction[]; item: FormStore } = $props();
    const shown = useShownActions(
        untrack(() => item),
        () => actions,
    );
</script>

{#each shown.current as { action, state } (action.name)}
    <FormActionTrigger {action} {state} store={item} place="affix" />
{/each}
