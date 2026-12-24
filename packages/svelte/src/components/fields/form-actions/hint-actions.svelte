<script lang="ts">
    import type { FormAction } from '@halogenhq/core';
    import { useFormActions } from './context';
    import FormTriggers from './form-triggers.svelte';

    let { actions }: { actions?: FormAction[] | null } = $props();
    const { store, shown } = useFormActions(() => actions);
</script>

{#if store && shown.current.length > 0}
    <span class="flex items-center gap-2">
        <FormTriggers shown={shown.current} {store} place="hint" loadingClass="h-5 w-16" />
    </span>
{/if}
