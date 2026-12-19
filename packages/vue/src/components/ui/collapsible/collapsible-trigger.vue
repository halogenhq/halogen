<script setup lang="ts">
import { CollapsibleTrigger as CollapsibleTriggerPrimitive } from '@ui-sdk/vue/collapsible';
</script>

<template>
    <CollapsibleTriggerPrimitive>
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CollapsibleTriggerPrimitive>
</template>
