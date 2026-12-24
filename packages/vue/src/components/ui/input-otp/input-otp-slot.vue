<script setup lang="ts">
import { OTPInputSlot } from '@ui-sdk/vue/otp-input';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { index, class: className } = defineProps<{ index: number; class?: HTMLAttributes['class'] }>();

const classes =
    'relative flex size-8 items-center justify-center border-y border-e border-input text-sm transition-all outline-none first:rounded-s-lg first:border-s last:rounded-e-lg aria-invalid:border-destructive data-[active=true]:z-10 data-[active=true]:border-ring data-[active=true]:ring-3 data-[active=true]:ring-ring/50 data-[active=true]:aria-invalid:border-destructive data-[active=true]:aria-invalid:ring-destructive/20 dark:bg-input/30 dark:data-[active=true]:aria-invalid:ring-destructive/40';
</script>

<template>
    <OTPInputSlot :index="index" :class="cn(classes, className)">
        <template #render="scope">
            <slot name="render" v-bind="scope">
                <div v-bind="scope.props" :data-active="scope.state.active ? 'true' : undefined">
                    <component :is="scope.children" />
                </div>
            </slot>
        </template>
        <template #default="{ state }">
            <slot :state="state">
                {{ state.char }}
                <div
                    v-if="state.hasFakeCaret"
                    class="pointer-events-none absolute inset-0 flex items-center justify-center"
                >
                    <div class="h-4 w-px animate-caret-blink bg-foreground duration-1000" />
                </div>
            </slot>
        </template>
    </OTPInputSlot>
</template>
