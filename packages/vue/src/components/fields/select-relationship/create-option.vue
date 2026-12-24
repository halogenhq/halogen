<script setup lang="ts">
import { PlusIcon } from '@lucide/vue';
import { ComboboxCreate } from '@ui-sdk/vue/combobox';
import { useTranslator } from '@/lib/i18n';

// The list's last option creates a related record named as the user typed.
const emit = defineEmits<{ create: [query: string] }>();
const t = useTranslator();
const create = (query: string) => emit('create', query);
</script>

<template>
    <ComboboxCreate
        v-slot="{ state }"
        :on-create="create"
        class="relative flex w-full cursor-default items-center gap-2 rounded-md py-1 ps-1.5 pe-8 text-sm outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0"
    >
        <PlusIcon aria-hidden="true" />
        <span class="truncate">{{ t('forms.fields.select.create_option_named', { query: state.query }) }}</span>
    </ComboboxCreate>
</template>
