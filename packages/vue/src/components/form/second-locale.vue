<script setup lang="ts">
import { userStorageKey, type ContentLocale, type FormStore } from '@halogenhq/core';
import { restoreSecondLocale, showSecondLocale } from '@halogenhq/core/content-locales';
import { Columns2Icon } from '@lucide/vue';
import { computed, onMounted } from 'vue';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { Toggle } from '@/components/ui/toggle';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useFormSelector } from '@/lib/use-form-store';

// Shows the translatable fields in a second locale too, which the browser keeps for the panel's other forms.
const { store, locales, first } = defineProps<{
    store: FormStore;
    locales: readonly ContentLocale[];
    first: string;
}>();
const t = useTranslator();
const auth = useAuth();
const panel = usePanel();
const second = useFormSelector(store, (form) => form.secondLocale);
const others = computed(() => locales.filter(({ code }) => code !== first));
const key = userStorageKey('second-locale', { auth: auth.value, panel: panel.value }, panel.value.path);
onMounted(() => restoreSecondLocale(store, key));
</script>

<template>
    <NameTip :name="t('forms.locales.show_second')">
        <template #render="{ props, children }">
            <Toggle
                v-bind="props"
                size="sm"
                variant="outline"
                :pressed="second !== null"
                @pressed-change="(pressed: boolean) => showSecondLocale(store, key, pressed ? locales[0].code : null)"
            >
                <component :is="children" />
            </Toggle>
        </template>
        <Columns2Icon aria-hidden="true" />
    </NameTip>
    <Segmented
        v-if="second !== null && others.length > 1"
        :aria-label="t('forms.locales.second')"
        size="sm"
        :value="second"
        @update:value="(code: string) => showSecondLocale(store, key, code)"
    >
        <Segment
            v-for="{ code, label } in others"
            :key="code"
            :value="code"
            class="h-7 text-muted-foreground aria-pressed:text-foreground"
        >
            {{ label }}
        </Segment>
    </Segmented>
</template>
