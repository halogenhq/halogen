<script setup lang="ts">
import { CollapsiblePanel as CollapsiblePanelPrimitive } from '@ui-sdk/vue/collapsible';
</script>

<template>
    <CollapsiblePanelPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CollapsiblePanelPrimitive>
</template>
