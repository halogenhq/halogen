<script setup lang="ts">
import { MenuSub as MenuSubPrimitive } from '@ui-sdk/vue/menu';
</script>

<template>
    <MenuSubPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </MenuSubPrimitive>
</template>
