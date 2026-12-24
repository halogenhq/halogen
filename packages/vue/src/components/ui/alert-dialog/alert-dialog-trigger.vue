<script setup lang="ts">
import { AlertDialogTrigger as AlertDialogTriggerPrimitive } from '@ui-sdk/vue/alert-dialog';
</script>

<template>
    <AlertDialogTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </AlertDialogTriggerPrimitive>
</template>
