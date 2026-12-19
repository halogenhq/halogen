<script setup lang="ts">
import { MenuGroup as DropdownMenuGroupPrimitive } from '@ui-sdk/vue/menu';
</script>

<template>
    <DropdownMenuGroupPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuGroupPrimitive>
</template>
