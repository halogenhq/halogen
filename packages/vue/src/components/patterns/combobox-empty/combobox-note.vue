<script setup lang="ts">
import { ComboboxStatus } from '@ui-sdk/vue/combobox';
</script>

<template>
    <!-- What a list that isn't empty says under its options, as a request that failed beside those found before. -->
    <ComboboxStatus class="border-t border-border px-2 py-1.5 text-xs text-muted-foreground">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxStatus>
</template>
