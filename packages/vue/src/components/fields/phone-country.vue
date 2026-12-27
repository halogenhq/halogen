<script setup lang="ts">
import { phoneCountries } from '@halogenhq/core/phone';
import { computed, ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
import PopupSearch from '@/components/patterns/popup-search.vue';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { InputGroupButton, InputGroupText } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useLanguage, useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { countries, country, locked } = defineProps<{
    countries: string[] | undefined;
    country: string | null;
    withCallingCode: boolean;
    locked: boolean;
    // The popup opens under the whole field.
    anchor?: HTMLElement;
}>();
const emit = defineEmits<{ change: [country: string] }>();
const t = useTranslator();
const language = useLanguage();
const announcement = useListAnnouncement();
const sheet = useIsBelow('sm');
const button = useTemplateRef<ComponentPublicInstance>('button');
// The search is the popup's, so it starts empty at each opening, and the focus goes back to the button.
const query = ref('');

const offered = computed(() => phoneCountries(countries, language.value));
const byCode = computed(() => new Map(offered.value.map((each) => [each.code, each])));
const items = computed(() =>
    offered.value.map(({ code, name, callingCode }) => ({
        value: code,
        label: name,
        keywords: [code, callingCode, callingCode.slice(1)],
    })),
);
// A pasted number may be of a country that the input doesn't offer, which the server then refuses.
const chosen = computed(() =>
    country === null ? undefined : (byCode.value.get(country) ?? phoneCountries([country], language.value)[0]),
);
// The name holds the text that the button shows, which a voice control user says.
const label = computed(() =>
    chosen.value
        ? t('forms.fields.phone.country', {
              country: chosen.value.name,
              code: `${chosen.value.code} ${chosen.value.callingCode}`,
          })
        : t('forms.fields.phone.pick'),
);
const isFixed = computed(() => locked || (offered.value.length === 1 && offered.value[0].code === country));
const NONE = '—';
</script>

<template>
    <InputGroupText v-if="isFixed" class="gap-1 ps-0.5 tabular-nums">
        <span class="sr-only">{{ chosen ? label : null }}</span>
        <span aria-hidden="true" class="contents">
            <span>{{ chosen?.code ?? NONE }}</span>
            {{ ' ' }}
            <span v-if="withCallingCode && chosen" class="text-muted-foreground">{{ chosen.callingCode }}</span>
        </span>
    </InputGroupText>
    <Combobox
        v-else
        v-model:query="query"
        :items="items"
        :value="country"
        :announcement="announcement"
        :presentation="sheet ? 'sheet' : 'popover'"
        @value-change="(next: string | null) => next && next !== country && emit('change', next)"
        @open-change="(open: boolean) => open && (query = '')"
        @open-change-complete="(open: boolean) => open || elementOf(button)?.focus()"
    >
        <ComboboxTrigger ref="button" :aria-label="label">
            <template #render="{ props, children }">
                <InputGroupButton v-bind="props" class="relative hit-area text-foreground tabular-nums">
                    <component :is="children" />
                </InputGroupButton>
            </template>
            <span>{{ chosen?.code ?? NONE }}</span>
            {{ ' ' }}
            <span v-if="withCallingCode && chosen" class="text-muted-foreground">{{ chosen.callingCode }}</span>
        </ComboboxTrigger>
        <ComboboxContent
            :anchor="anchor"
            class="responsive-dialog min-w-64! data-[presentation=sheet]:h-dvh data-[presentation=popover]:max-h-[max(var(--available-height),12rem)]"
            :aria-label="t('forms.fields.phone.pick')"
        >
            <PopupSearch
                :autofocus="!sheet"
                :label="t('forms.fields.phone.search')"
                :placeholder="t('forms.fields.phone.search')"
            />
            <ComboboxEmpty>{{ t('forms.fields.phone.empty') }}</ComboboxEmpty>
            <ComboboxList v-slot="{ state }" class="group-data-[presentation=sheet]/combobox-content:max-h-none">
                <ComboboxItem
                    v-for="{ value } in state.items as { value: string }[]"
                    :key="value"
                    :value="value"
                    :label="byCode.get(value)!.name"
                >
                    <span class="truncate">{{ byCode.get(value)!.name }}</span>
                    <span dir="ltr" class="ms-auto text-muted-foreground tabular-nums">
                        {{ byCode.get(value)!.callingCode }}
                    </span>
                </ComboboxItem>
            </ComboboxList>
        </ComboboxContent>
    </Combobox>
</template>
