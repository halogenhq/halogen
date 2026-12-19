<script setup lang="ts">
import { Popover as PopoverPrimitive } from '@ui-sdk/vue/popover';
</script>

<template>
    <PopoverPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </PopoverPrimitive>
</template>
