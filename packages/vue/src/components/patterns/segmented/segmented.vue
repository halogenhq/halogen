<script setup lang="ts">
import { ToggleGroup } from '@/components/ui/toggle-group';

// One of a set, as joined buttons: what a list shows, not a value that a form holds, whose edge is a field's.
// A segment's tooltip renders after it, which would keep the registry's group from rounding the last one.
const ROUND_END = '[&>button:last-of-type]:rounded-e-lg!';

const { value } = defineProps<{ value: string }>();
const emit = defineEmits<{ 'update:value': [value: string] }>();

function pick([next]: string[]) {
    if (next !== undefined && next !== value) emit('update:value', next);
}
</script>

<template>
    <ToggleGroup
        variant="outline"
        :spacing="0"
        :deselectable="false"
        :class="ROUND_END"
        :value="[value]"
        @update:value="pick"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ToggleGroup>
</template>
