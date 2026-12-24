<script setup lang="ts">
import { Dialog as DialogPrimitive } from '@ui-sdk/vue/dialog';
</script>

<template>
    <DialogPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DialogPrimitive>
</template>
