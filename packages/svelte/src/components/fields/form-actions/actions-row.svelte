<script lang="ts">
    import type { FormAction } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import { useFormActions } from './context';
    import FormTriggers from './form-triggers.svelte';

    // An action among the form's components or in a section's header writes nothing.
    let { actions, class: className }: { actions: FormAction[]; class?: string } = $props();
    const { store, shown } = useFormActions(() => actions);
</script>

{#if store && shown.current.length > 0}
    <div class={cn('flex flex-wrap items-center gap-2', className)}>
        <FormTriggers shown={shown.current} {store} place="row" loadingClass="h-8 w-24" />
    </div>
{/if}
