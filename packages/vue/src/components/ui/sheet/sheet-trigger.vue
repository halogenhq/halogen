<script setup lang="ts">
import { DialogTrigger as SheetTriggerPrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <SheetTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SheetTriggerPrimitive>
</template>
