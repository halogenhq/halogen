<script setup lang="ts">
import { SearchIcon } from '@lucide/vue';
import { CommandInput as CommandInputPrimitive } from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { InputGroup, InputGroupAddon } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

defineOptions({ inheritAttrs: false });

const { placeholder, class: className } = defineProps<{
    placeholder?: string;
    class?: HTMLAttributes['class'];
}>();
const t = useTranslator();

const wrapperClasses = 'p-1 pb-0';
const groupClasses = 'h-8! rounded-lg! border-input/30 bg-input/30 shadow-none! *:data-[slot=input-group-addon]:ps-2!';
const classes = 'w-full text-sm outline-hidden disabled:cursor-not-allowed disabled:opacity-50';
const iconClasses = 'size-4 shrink-0 opacity-50';
</script>

<template>
    <div data-slot="command-input-wrapper" :class="wrapperClasses">
        <InputGroup :class="groupClasses">
            <CommandInputPrimitive
                :aria-label="placeholder || t('layout.search')"
                :placeholder="placeholder"
                :class="cn(classes, className)"
                v-bind="$attrs"
            >
                <template v-for="(_, slot) in $slots" #[slot]="scope">
                    <slot :name="slot" v-bind="scope ?? {}" />
                </template>
            </CommandInputPrimitive>
            <InputGroupAddon>
                <SearchIcon :class="iconClasses" aria-hidden="true" />
            </InputGroupAddon>
        </InputGroup>
    </div>
</template>
