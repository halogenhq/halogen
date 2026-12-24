<script setup lang="ts">
import { TooltipTrigger as TooltipTriggerPrimitive } from '@ui-sdk/vue/tooltip';
</script>

<template>
    <TooltipTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </TooltipTriggerPrimitive>
</template>
