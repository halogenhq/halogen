<script setup lang="ts">
import { CircleHelpIcon } from '@lucide/vue';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

// A press opens and closes the tooltip too, as on a touch screen, which has no hover (UI SDK's toggleable tooltip).
defineProps<{ text: string; tabIndex?: number }>();
</script>

<template>
    <Tooltip toggleable type="label">
        <TooltipTrigger
            :tabindex="tabIndex"
            class="ms-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
            <CircleHelpIcon class="size-3.5" aria-hidden="true" />
        </TooltipTrigger>
        <TooltipContent>{{ text }}</TooltipContent>
    </Tooltip>
</template>
