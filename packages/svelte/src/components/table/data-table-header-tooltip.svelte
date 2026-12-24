<script lang="ts">
    import CircleHelpIcon from '@lucide/svelte/icons/circle-help';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

    // A press opens and closes the tooltip too, as on a touch screen, which has no hover (UI SDK's toggleable tooltip).
    let { text, tabIndex }: { text: string; tabIndex?: number } = $props();
</script>

<Tooltip toggleable type="label">
    <TooltipTrigger
        class="ms-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        tabindex={tabIndex}
    >
        <CircleHelpIcon class="size-3.5" aria-hidden="true" />
    </TooltipTrigger>
    <TooltipContent>{text}</TooltipContent>
</Tooltip>
