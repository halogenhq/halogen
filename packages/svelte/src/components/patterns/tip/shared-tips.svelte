<script lang="ts">
    import { createPopoverController } from '@ui-sdk/svelte/popover';
    import { createTooltipController } from '@ui-sdk/svelte/tooltip';
    import { setContext, type Snippet } from 'svelte';
    import Content from '@/components/content.svelte';
    import { Popover } from '@/components/ui/popover';
    import { Tooltip, TooltipContent } from '@/components/ui/tooltip';
    import type { Content as Said } from '@/types';
    import { REASON_DELAY, SHARED_TIPS, type SharedTipControllers } from './context';
    import ReasonContent from './reason-content.svelte';

    // One tooltip and one popover for every `Tip` and `Reason` in `children`, such as a table's rows, which each open on
    // the trigger that asks.
    let { children: content }: { children: Snippet } = $props();
    const tip = createTooltipController<Said>();
    const reason = createPopoverController<string>();
    setContext<SharedTipControllers>(SHARED_TIPS, { tip, reason });
</script>

{@render content()}
<Tooltip controller={tip} type="description">
    <TooltipContent>
        {#snippet children(state)}<Content of={state.payload as Said | undefined} />{/snippet}
    </TooltipContent>
</Tooltip>
<Popover controller={reason} openOnHover delay={REASON_DELAY}>
    <ReasonContent>
        {#snippet children(state)}{state.payload}{/snippet}
    </ReasonContent>
</Popover>
