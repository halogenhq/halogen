<script lang="ts">
    import type { FormLocales } from '@halogenhq/core';
    import { addressInLocale, startingLocale } from '@halogenhq/core/content-locales';
    import { router, usePage } from '@inertiajs/svelte';
    import ContentLocaleSwitcher from './content-locale-switcher.svelte';

    // The server reads a View page's translatable entries in the page's `?locale=`, so a switch visits the page in
    // another.
    let { locales }: { locales: FormLocales } = $props();
    const page = usePage();

    function visit(locale: string) {
        router.visit(addressInLocale(page.url, locale), {
            preserveScroll: true,
            preserveState: true,
            replace: true,
        });
    }
</script>

<ContentLocaleSwitcher
    locales={locales.available}
    value={startingLocale(locales, page.url) ?? locales.active}
    onChange={visit}
/>
