<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

defineProps<{ title: string; collapsible: boolean; collapsed: boolean }>();
defineEmits<{ toggle: [] }>();
</script>

<template>
    <span v-if="!collapsible" class="font-medium">{{ title }}</span>
    <Button
        v-else
        type="button"
        variant="ghost"
        size="sm"
        class="-ms-2.75"
        :aria-expanded="!collapsed"
        @click="$emit('toggle')"
    >
        <ChevronRightIcon
            aria-hidden="true"
            :class="
                cn(
                    'transition-transform duration-100 motion-reduce:transition-none',
                    collapsed ? 'rtl:rotate-180' : 'rotate-90',
                )
            "
        />
        <span class="font-medium">{{ title }}</span>
    </Button>
</template>
