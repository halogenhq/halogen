<script setup lang="ts">
import { MenuTrigger as DropdownMenuTriggerPrimitive } from '@ui-sdk/vue/menu';
</script>

<template>
    <DropdownMenuTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuTriggerPrimitive>
</template>
