<script lang="ts">
    import { recordActionRun } from '@halogenhq/core/action-items';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { useActionKeyBindings } from '@/lib/use-action-key-bindings.svelte';
    import ItemTrigger from './item-trigger.svelte';
    import type { RecordActionsProps } from './run';

    // The built-in Edit and View are links to the record's pages. An action that the policy denies with
    // `authorizationNotification` shows the denial as a toast, and doesn't run.
    let { view, inline, class: className, ...props }: RecordActionsProps = $props();
    const t = useTranslator();
    const shown = $derived(recordActionRun(props, t, toast));
    useActionKeyBindings(
        () => actionsOf(props.items),
        () => shown,
    );
</script>

<div class={cn('flex items-center justify-end gap-3', className)}>
    {#each props.items as item, index ('group' in item ? index : item.name)}
        <ItemTrigger {item} {shown} {view} {inline} />
    {/each}
</div>
