<script setup lang="ts">
import { DialogTrigger as DialogTriggerPrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <DialogTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </DialogTriggerPrimitive>
</template>
