<script setup lang="ts">
import { colorClass, fieldUrl, isBlankText, isComposing, type SplitKey, type TagsInput } from '@halogenhq/core';
import { suggestedTags, typedTags } from '@halogenhq/core/tags';
import { announce } from '@ui-sdk/core';
import type { ComboboxQueryChangeReason, ListAnnouncement } from '@ui-sdk/vue/combobox';
import { computed, ref } from 'vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import ValueChips, { CHIPS_BOX } from '@/components/fields/value-chips.vue';
import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
import {
    Combobox,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxItem,
    ComboboxList,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { component, value, disabled, optionsUrl, path, recordKey } = defineProps<
    ControlProps<TagsInput> & { optionsUrl: string; path: string; recordKey?: string }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const results = useListAnnouncement();
const anchor = useComboboxAnchor();

// The list closes as the person moves on from the input, which keeps the text they typed.
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

const tags = computed(() => (Array.isArray(value) ? value.map(String) : []));
const query = ref('');
const editable = computed(() => !disabled && !component.readOnly);
const found = useRelatedSearch(
    () => ({
        url: fieldUrl(optionsUrl, path, 'options', recordKey),
        preload: false,
        params: {},
        debounce: component.searchDebounce ?? undefined,
    }),
    () => [],
);
const suggested = computed(() =>
    suggestedTags(
        component,
        query.value,
        found.options.value.map((option) => option.value),
    ),
);
const search = computed(() => {
    const { status, onOpenChange } = found.props.value;
    return component.searchResults ? { filter: false as const, status, onOpenChange } : {};
});

function write(text: string, composing?: boolean) {
    if (component.searchResults && text !== query.value) found.search(text, { composing });
    query.value = text;
}

// A list without a match refuses nothing where the user may add a tag of their own.
const announcement = (change: ListAnnouncement) => {
    const isHeard = component.withoutNewTags || change.type === 'removed' || change.loading || change.count > 0;
    return isHeard ? results(change) : '';
};

// Says which tags came, since the list has nothing to say about a tag that it doesn't offer.
function take(next: string[]) {
    const added = next.filter((tag) => !tags.value.includes(tag));
    if (added.length > 0) announce(t('controls.added', { label: added.join(', ') }));
    emit('change', next);
}

// Returns what the input takes no tag of, which stays in it until the person moves on.
function add(typed: string) {
    const { added, unknown } = typedTags(component, typed, tags.value, suggested.value);
    if (added.length > 0) take([...tags.value, ...added]);
    return unknown;
}

function split(event: KeyboardEvent) {
    if (!editable.value || isComposing(event) || !component.splitKeys?.includes(event.key as SplitKey)) return;
    const isTab = event.key === 'Tab';
    if (isTab && isBlankText(query.value)) return;
    const unknown = add(query.value);
    if (isTab && unknown.length > 0) return;
    event.preventDefault();
    write(unknown.join(component.separator ?? ''));
}

function onQueryChange(typed: string, details: { reason: ComboboxQueryChangeReason; composing?: boolean }) {
    if (LEAVING.has(details.reason)) {
        add(query.value);
        return write('');
    }
    const { separator } = component;
    const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
    if (!separator || end < 0) return write(typed, details.composing);
    write([...add(typed.slice(0, end)), typed.slice(end + separator.length)].join(separator));
}

function onValueChange(next: string[]) {
    if (component.maxItems == null || next.length <= component.maxItems) take(next);
}
</script>

<template>
    <Combobox
        multiple
        :allow-custom-value="!component.withoutNewTags"
        v-bind="search"
        :announcement="announcement"
        :name="component.name"
        :value="tags"
        :query="query"
        :disabled="disabled"
        :read-only="component.readOnly ?? undefined"
        @value-change="onValueChange"
        @query-change="onQueryChange"
    >
        <ComboboxChips ref="anchor" :class="cn(CHIPS_BOX, disabled && 'opacity-50')">
            <ValueChips
                v-slot="{ value: tag }"
                :name-of="(tag) => tag"
                :remove-label="editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined"
                :reorderable="editable && !!component.reorderable"
                :buttons="!component.withoutReorderingButtons"
                :class="component.color ? colorClass(component.color, 'subtle') : undefined"
                @reorder="(keys) => emit('change', keys)"
                >{{ component.tagPrefix }}{{ tag }}{{ component.tagSuffix }}</ValueChips
            >
            <ComboboxChipsInput
                :id="id"
                :placeholder="editable ? (component.placeholder ?? t('forms.fields.tags.placeholder')) : undefined"
                enterkeyhint="enter"
                :aria-invalid="!!error"
                :aria-describedby="ariaDescribedBy"
                class="placeholder:text-muted-foreground max-md:text-base"
                @keydown="split"
                @blur="emit('blur')"
            />
        </ComboboxChips>
        <ComboboxContent
            :anchor="anchor"
            :class="component.withoutNewTags ? undefined : 'not-has-[[role=option]:not([hidden])]:hidden'"
        >
            <ComboboxEmpty v-if="component.withoutNewTags" v-slot="{ state }">{{
                state.loading
                    ? t('forms.fields.select.searching')
                    : found.failed.value
                      ? t('forms.fields.select.failed')
                      : (component.emptyMessage ?? t('forms.fields.select.empty'))
            }}</ComboboxEmpty>
            <ComboboxList>
                <ComboboxItem v-for="suggestion in suggested" :key="suggestion" :value="suggestion">
                    {{ suggestion }}
                </ComboboxItem>
            </ComboboxList>
        </ComboboxContent>
    </Combobox>
</template>
