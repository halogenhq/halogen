<script setup lang="ts">
import { MenuRadioGroup as DropdownMenuRadioGroupPrimitive } from '@ui-sdk/vue/menu';
</script>

<template>
    <DropdownMenuRadioGroupPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuRadioGroupPrimitive>
</template>
