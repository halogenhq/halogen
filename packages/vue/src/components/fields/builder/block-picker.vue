<script setup lang="ts">
import type { Builder, BuilderBlock } from '@halogenhq/core';
import { blockGroups } from '@halogenhq/core/list-fields';
import { computed, ref } from 'vue';
import Icon from '@/components/icon.vue';
import { Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from '@/components/ui/command';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';
import { useListAnnouncement } from '@/lib/use-list-announcement';

// The trigger adds the builder's only type, or opens the types. One that the list holds its `maxItems` of shows, but
// can't be picked.
const { component } = defineProps<{ component: Builder; offered: (block: BuilderBlock) => boolean }>();
const emit = defineEmits<{ pick: [block: BuilderBlock] }>();
defineSlots<{ trigger: (scope: { props: Record<string, unknown> }) => unknown }>();
const t = useTranslator();
const announcement = useListAnnouncement();
const open = ref(false);
const groups = computed(() => blockGroups(component.blocks));

function pick(block: BuilderBlock) {
    open.value = false;
    emit('pick', block);
}
</script>

<template>
    <slot
        v-if="component.blocks.length === 1"
        name="trigger"
        :props="{ onClick: () => emit('pick', component.blocks[0]) }"
    />
    <Popover v-else-if="component.searchable" v-model:open="open">
        <PopoverTrigger>
            <template #render="{ props }"><slot name="trigger" :props="props" /></template>
        </PopoverTrigger>
        <PopoverContent align="start" class="min-w-56 p-0">
            <Command :announcement="announcement">
                <CommandInput
                    :aria-label="t('forms.fields.builder.search')"
                    :placeholder="t('forms.fields.builder.search')"
                />
                <CommandEmpty>{{ t('forms.fields.builder.empty') }}</CommandEmpty>
                <CommandList>
                    <CommandGroup v-for="{ heading, blocks } in groups" :key="heading ?? ''" :heading="heading">
                        <CommandItem
                            v-for="block in blocks"
                            :key="block.name"
                            :value="block.name"
                            :keywords="[block.label]"
                            :disabled="!offered(block)"
                            @select="pick(block)"
                        >
                            <Icon v-if="block.icon" :name="block.icon" aria-hidden="true" />
                            {{ block.label }}
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </PopoverContent>
    </Popover>
    <DropdownMenu v-else>
        <DropdownMenuTrigger>
            <template #render="{ props }"><slot name="trigger" :props="props" /></template>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" class="min-w-56">
            <DropdownMenuGroup v-for="{ heading, blocks } in groups" :key="heading ?? ''">
                <DropdownMenuLabel v-if="heading">{{ heading }}</DropdownMenuLabel>
                <DropdownMenuItem
                    v-for="block in blocks"
                    :key="block.name"
                    :disabled="!offered(block)"
                    @select="emit('pick', block)"
                >
                    <Icon v-if="block.icon" :name="block.icon" aria-hidden="true" />
                    {{ block.label }}
                </DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
