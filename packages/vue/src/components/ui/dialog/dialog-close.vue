<script setup lang="ts">
import { DialogClose as DialogClosePrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <DialogClosePrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DialogClosePrimitive>
</template>
