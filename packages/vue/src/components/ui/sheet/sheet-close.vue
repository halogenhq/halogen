<script setup lang="ts">
import { DialogClose as SheetClosePrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <SheetClosePrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SheetClosePrimitive>
</template>
