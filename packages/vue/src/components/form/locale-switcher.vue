<script setup lang="ts">
import { localeMarks, requiredLocales, type FormStore } from '@halogenhq/core';
import { addressInLocale, startingLocale } from '@halogenhq/core/content-locales';
import { router, usePage } from '@inertiajs/vue3';
import { watchPostEffect } from 'vue';
import { useFormSelector } from '@/lib/use-form-store';
import ContentLocaleSwitcher, { type Mark } from '@/components/form/content-locale-switcher.vue';
import SecondLocale from '@/components/form/second-locale.vue';

// The content locale that the form's translatable fields show, with a mark on each locale that has an error or a field
// without a value, and on each that needs one. A switch keeps every locale's unsaved input and sends nothing. A page's own form, `inAddress`, keeps
// the locale in the page's `?locale=`, as a View page's entries do, so that a reload, the relation managers' tables and
// their modals show the same one.
const { store, inAddress } = defineProps<{ store: FormStore; inAddress?: boolean }>();
const page = usePage();
const locales = useFormSelector(store, (form) => form.locales);
const locale = useFormSelector(store, (form) => form.locale);

watchPostEffect(() => {
    const { url } = page;
    if (!inAddress || !locales.value || locale.value === null) return;
    if (locale.value === startingLocale(locales.value, url)) return;
    router.replace({
        url: addressInLocale(url, locale.value),
        preserveScroll: true,
        preserveState: true,
    });
});

// One word a locale, in the switcher's order, so that a list of the same marks is the same.
const marks = useFormSelector(store, (form) => {
    if (!form.locales) return [];
    const marked = localeMarks(form.fields, form.values, form.errors, form.states, form.locales);
    return form.locales.available.map(({ code }): Mark => {
        const mark = marked.get(code);
        if (mark?.errors) return 'errors';
        return mark?.missing ? 'missing' : 'none';
    });
});
const required = useFormSelector(store, (form) =>
    form.locales ? requiredLocales(form.fields, form.states, form.operation, form.locales) : [],
);
</script>

<template>
    <ContentLocaleSwitcher
        v-if="locales && locale !== null"
        :locales="locales.available"
        :value="locale"
        :marks="marks"
        :required="required"
        @change="store.setLocale"
    >
        <SecondLocale v-if="locales.available.length > 1" :store="store" :locales="locales.available" :first="locale" />
    </ContentLocaleSwitcher>
</template>
