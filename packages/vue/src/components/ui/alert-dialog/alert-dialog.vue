<script setup lang="ts">
import { AlertDialog as AlertDialogPrimitive } from '@ui-sdk/vue/alert-dialog';
</script>

<template>
    <AlertDialogPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </AlertDialogPrimitive>
</template>
