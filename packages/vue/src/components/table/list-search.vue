<script setup lang="ts">
import { isComposing } from '@ui-sdk/core';
import { SearchIcon, XIcon } from '@lucide/vue';
import { useShortcutHint } from '@ui-sdk/vue/shortcuts';
import { computed, useTemplateRef } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { Kbd } from '@/components/ui/kbd';
import { useTranslator } from '@/lib/i18n';
import { useKeyBindings, useSingleKeyShortcuts } from '@/lib/use-key-bindings';

const KEYS = '/';

defineOptions({ inheritAttrs: false });

// Escape clears the search, and leaves an empty one's key to what the list sits in, such as a dialog.
const { hasShortcut } = defineProps<{
    // One list of the page, never a table that another page embeds, which it may have several of.
    hasShortcut: boolean;
}>();
const emit = defineEmits<{ clear: [] }>();
const value = defineModel<string>({ required: true });
const t = useTranslator();
const group = useTemplateRef<{ $el: HTMLElement }>('group');
const focus = () => group.value?.$el.querySelector('input')?.focus();
const { text: hint, ariaKeyshortcuts } = useShortcutHint(KEYS);
const singleKeys = useSingleKeyShortcuts();
useKeyBindings(() =>
    hasShortcut ? [{ id: 'halogen:list-search', label: t('table.search_list'), keys: KEYS, run: focus }] : [],
);
const showsKey = computed(() => hasShortcut && singleKeys.value);

function onEscape(event: KeyboardEvent) {
    if (value.value === '' || isComposing(event)) return;
    event.preventDefault();
    event.stopPropagation();
    emit('clear');
}
function clear() {
    emit('clear');
    focus();
}
</script>

<template>
    <InputGroup
        ref="group"
        class="min-w-0 flex-1 basis-40 @max-3xs/list:basis-full group-data-with-actions/toolbar:@max-xs/list:basis-full group-data-inline-chips/toolbar:w-70 group-data-inline-chips/toolbar:flex-initial group-data-inline-chips/toolbar:basis-auto @md/list:max-w-sm"
    >
        <InputGroupInput
            v-bind="$attrs"
            v-model="value"
            :aria-label="t('table.search')"
            :aria-keyshortcuts="showsKey ? ariaKeyshortcuts : undefined"
            maxlength="1000"
            class="text-ellipsis"
            @keydown.esc="onEscape"
        />
        <InputGroupAddon class="@max-xs/list:hidden">
            <AliasedIcon alias="tablesSearchField" :fallback="SearchIcon" aria-hidden="true" />
        </InputGroupAddon>
        <InputGroupAddon v-if="value !== ''" align="inline-end">
            <InputGroupButton size="icon-xs" :aria-label="t('table.clear_search')" @click="clear">
                <XIcon aria-hidden="true" />
            </InputGroupButton>
        </InputGroupAddon>
        <InputGroupAddon v-else-if="showsKey" align="inline-end" class="hidden pointer-fine:flex">
            <Kbd aria-hidden="true">{{ hint }}</Kbd>
        </InputGroupAddon>
    </InputGroup>
</template>
