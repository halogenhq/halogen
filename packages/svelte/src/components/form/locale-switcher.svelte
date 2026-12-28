<script lang="ts">
    import { localeMarks, requiredLocales, type FormStore } from '@halogenhq/core';
    import { addressInLocale, startingLocale } from '@halogenhq/core/content-locales';
    import { router, usePage } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import ContentLocaleSwitcher, { type Mark } from './content-locale-switcher.svelte';
    import SecondLocale from './second-locale.svelte';

    // The content locale that the form's translatable fields show, with a mark on each locale that has an error or a
    // field without a value, and on each that needs one. A switch keeps every locale's unsaved input and sends nothing. A page's own form,
    // `inAddress`, keeps the locale in the page's `?locale=`, as a View page's entries do, so that a reload, the
    // relation managers' tables and their modals show the same one.
    let { store: given, inAddress = false }: { store: FormStore; inAddress?: boolean } = $props();
    const store = untrack(() => given);
    const page = usePage();
    const locales = useFormSelector(store, (form) => form.locales);
    const locale = useFormSelector(store, (form) => form.locale);

    const url = $derived(page.url);
    $effect(() => {
        if (!inAddress || !locales.current || locale.current === null) return;
        if (locale.current === startingLocale(locales.current, url)) return;
        router.replace({
            url: addressInLocale(url, locale.current),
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

{#if locales.current && locale.current !== null}
    <ContentLocaleSwitcher
        locales={locales.current.available}
        value={locale.current}
        marks={marks.current}
        required={required.current}
        onChange={store.setLocale}
    >
        {#if locales.current.available.length > 1}
            <SecondLocale {store} locales={locales.current.available} first={locale.current} />
        {/if}
    </ContentLocaleSwitcher>
{/if}
