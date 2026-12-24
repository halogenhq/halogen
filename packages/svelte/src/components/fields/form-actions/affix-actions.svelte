<script lang="ts">
    import type { FormAction } from '@halogenhq/core';
    import { InputGroupAddon } from '@/components/ui/input-group';
    import { useFormActions } from './context';
    import FormTriggers from './form-triggers.svelte';

    let { actions, align }: { actions?: FormAction[] | null; align: 'inline-start' | 'inline-end' } = $props();
    const { store, shown } = useFormActions(() => actions);
</script>

{#if store && shown.current.length > 0}
    <InputGroupAddon {align}>
        <FormTriggers shown={shown.current} {store} place="affix" loadingClass="size-6" />
    </InputGroupAddon>
{/if}
