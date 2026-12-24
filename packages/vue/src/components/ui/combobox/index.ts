import { shallowRef, type ComponentPublicInstance } from 'vue';

export { Combobox, ComboboxValue } from '@ui-sdk/vue/combobox';
export { default as ComboboxChip } from './combobox-chip.vue';
export { default as ComboboxChips } from './combobox-chips.vue';
export { default as ComboboxChipsInput } from './combobox-chips-input.vue';
export { default as ComboboxContent } from './combobox-content.vue';
export { default as ComboboxEmpty } from './combobox-empty.vue';
export { default as ComboboxGroup } from './combobox-group.vue';
export { default as ComboboxInput } from './combobox-input.vue';
export { default as ComboboxItem } from './combobox-item.vue';
export { default as ComboboxLabel } from './combobox-label.vue';
export { default as ComboboxList } from './combobox-list.vue';
export { default as ComboboxTrigger } from './combobox-trigger.vue';

export function useComboboxAnchor() {
    return shallowRef<HTMLElement | ComponentPublicInstance | null>(null);
}
export { default as ComboboxSeparator } from './combobox-separator.vue';
