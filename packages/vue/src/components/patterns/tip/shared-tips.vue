<script setup lang="ts">
import { createPopoverController } from '@ui-sdk/vue/popover';
import { createTooltipController } from '@ui-sdk/vue/tooltip';
import { provide } from 'vue';
import { Popover } from '@/components/ui/popover';
import { Tooltip, TooltipContent } from '@/components/ui/tooltip';
import { DrawnText, REASON_DELAY, SHARED_TIPS, type TipText } from './context';
import ReasonContent from './reason-content.vue';

// One tooltip and one popover for every `Tip` and `Reason` in the slot, such as a table's rows, which each open on the
// trigger that asks.
const tip = createTooltipController<TipText>();
const reason = createPopoverController<string>();
provide(SHARED_TIPS, { tip, reason });
</script>

<template>
    <slot />
    <Tooltip :controller="tip" type="description">
        <TooltipContent v-slot="{ state }"><DrawnText :of="state.payload as TipText | undefined" /></TooltipContent>
    </Tooltip>
    <Popover :controller="reason" open-on-hover :delay="REASON_DELAY">
        <ReasonContent v-slot="{ state }">{{ state.payload }}</ReasonContent>
    </Popover>
</template>
