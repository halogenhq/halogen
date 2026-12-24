<script lang="ts">
    import { ActionIcon } from '@/components/actions/builtin-actions';
    import type { DrawnTrigger } from './draw';
    import LoadedBadge from './loaded-badge.svelte';
    import TriggerContent from './trigger-content.svelte';

    let { trigger }: { trigger: DrawnTrigger } = $props();
</script>

{#snippet icon()}<ActionIcon action={trigger.action} class={trigger.iconClass} />{/snippet}
{#snippet badge()}<LoadedBadge action={trigger.action} inline={trigger.view !== 'iconButton'} />{/snippet}

<TriggerContent
    view={trigger.view}
    look={trigger.action}
    label={trigger.label}
    icon={trigger.hasIcon ? icon : undefined}
    badge={trigger.action.countBadge ? badge : undefined}
/>
