<script setup lang="ts">
import { Dialog as SheetPrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <SheetPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SheetPrimitive>
</template>
