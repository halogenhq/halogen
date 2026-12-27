<script setup lang="ts">
import { timeRuns } from '@halogenhq/core/date-time';
import { TimeInput, TimeInputSegment } from '@ui-sdk/vue/time-input';
import type { HTMLAttributes } from 'vue';
import { InputGroup } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';

// UI SDK's segmented time in the registry's input group, which draws the focus and the invalid ring of the controls in
// it. A segment is a 24 px target that holds two digits, and the day period, such as PM or CH, as wide as its text.
const { invalid, class: className } = defineProps<{ invalid?: boolean; class?: HTMLAttributes['class'] }>();

const classes = 'w-fit min-w-28 shrink-0 px-2 text-sm tabular-nums pointer-coarse:text-base';
</script>

<template>
    <TimeInput :aria-invalid="invalid" :class="cn(classes, className)">
        <template #render="{ props, children }">
            <InputGroup v-bind="props"><component :is="children" /></InputGroup>
        </template>
        <template #default="{ state }">
            <span v-for="run in timeRuns(state.segments)" :key="run.key" :dir="run.dir" class="flex items-center">
                <template v-for="segment in run.segments" :key="segment.key">
                    <TimeInputSegment
                        v-if="segment.editable"
                        :segment="segment"
                        :aria-invalid="invalid"
                        class="min-h-6 min-w-6 rounded-sm bg-transparent text-center outline-none field-sizing-content focus:bg-accent focus:text-accent-foreground data-empty:text-muted-foreground"
                    >
                        <!-- The slot whose focus and invalid state the group reads, in place of the segment's own. -->
                        <template #render="{ props }"
                            ><input v-bind="props" data-slot="input-group-control"
                        /></template>
                    </TimeInputSegment>
                    <TimeInputSegment v-else :segment="segment" />
                </template>
            </span>
        </template>
    </TimeInput>
</template>
