<script setup lang="ts">
import { Collapsible as CollapsiblePrimitive } from '@ui-sdk/vue/collapsible';
</script>

<template>
    <CollapsiblePrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CollapsiblePrimitive>
</template>
