<script setup lang="ts">
import { HoverCard as HoverCardPrimitive } from '@ui-sdk/vue/hover-card';
</script>

<template>
    <HoverCardPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </HoverCardPrimitive>
</template>
