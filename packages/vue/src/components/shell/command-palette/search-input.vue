<script setup lang="ts">
import { SearchIcon, XIcon } from '@lucide/vue';
import { CommandInput } from '@ui-sdk/vue/command';
import { Button } from '@/components/patterns/button';
import { DialogClose } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';

// A phone has no Escape, so a button beside the input closes the palette there.
const { placeholder } = defineProps<{ placeholder: string }>();
const t = useTranslator();
</script>

<template>
    <div class="flex h-13 shrink-0 items-center gap-3 border-b ps-4 pe-2">
        <SearchIcon aria-hidden="true" class="size-4 shrink-0 text-muted-foreground" />
        <CommandInput
            :aria-label="placeholder"
            :placeholder="placeholder"
            class="h-full min-w-0 flex-1 bg-transparent text-base outline-none placeholder:text-muted-foreground"
        />
        <DialogClose :aria-label="t('layout.close')">
            <template #render="{ props, children }">
                <Button variant="ghost" size="icon" class="sm:hidden" v-bind="props">
                    <component :is="children" />
                </Button>
            </template>
            <XIcon aria-hidden="true" />
        </DialogClose>
    </div>
</template>
