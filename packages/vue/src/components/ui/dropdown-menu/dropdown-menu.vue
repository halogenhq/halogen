<script setup lang="ts">
import { Menu as DropdownMenuPrimitive } from '@ui-sdk/vue/menu';
</script>

<template>
    <DropdownMenuPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuPrimitive>
</template>
