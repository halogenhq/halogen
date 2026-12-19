<script setup lang="ts">
import { Toggle as TogglePrimitive } from '@ui-sdk/vue/toggle';
import { computed, inject, type HTMLAttributes } from 'vue';
import { toggleVariants } from '@/components/ui/toggle.vue';
import { cn } from '@/lib/cn';
import { toggleGroupKey, type ToggleGroupContext } from './context';

const {
    variant = 'default',
    size = 'default',
    class: className,
} = defineProps<{
    variant?: ToggleGroupContext['variant'];
    size?: ToggleGroupContext['size'];
    class?: HTMLAttributes['class'];
}>();

const context = inject(toggleGroupKey, { size: 'default', variant: 'default', spacing: 2, orientation: 'horizontal' });

const groupVariant = computed(() => context.variant || variant);
const groupSize = computed(() => context.size || size);

const classes =
    'shrink-0 group-data-[spacing=0]/toggle-group:rounded-none group-data-[spacing=0]/toggle-group:px-2 focus:z-10 focus-visible:z-10 group-data-[spacing=0]/toggle-group:has-data-[icon=inline-end]:pe-1.5 group-data-[spacing=0]/toggle-group:has-data-[icon=inline-start]:ps-1.5 group-data-horizontal/toggle-group:data-[spacing=0]:first:rounded-s-lg group-data-vertical/toggle-group:data-[spacing=0]:first:rounded-t-lg group-data-horizontal/toggle-group:data-[spacing=0]:last:rounded-e-lg group-data-vertical/toggle-group:data-[spacing=0]:last:rounded-b-lg group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:border-s-0 group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:border-t-0 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-s group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-t';
</script>

<template>
    <TogglePrimitive
        :data-variant="groupVariant"
        :data-size="groupSize"
        :data-spacing="context.spacing"
        :class="cn(classes, toggleVariants({ variant: groupVariant, size: groupSize }), className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </TogglePrimitive>
</template>
