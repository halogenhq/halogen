<script setup lang="ts">
import { PopoverTrigger as PopoverTriggerPrimitive } from '@ui-sdk/vue/popover';
</script>

<template>
    <PopoverTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </PopoverTriggerPrimitive>
</template>
