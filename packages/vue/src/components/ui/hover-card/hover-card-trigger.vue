<script setup lang="ts">
import { HoverCardTrigger as HoverCardTriggerPrimitive } from '@ui-sdk/vue/hover-card';
</script>

<template>
    <HoverCardTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </HoverCardTriggerPrimitive>
</template>
