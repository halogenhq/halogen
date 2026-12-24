import type { Page } from '@inertiajs/core';
import { reactive } from 'vue';
import { english } from '@/test/catalog';

// What `usePage` answers in the tests, which a test changes as a visit would.
export const page = reactive({
    component: 'Halogen/Dashboard',
    url: '/admin',
    version: null,
    flash: {},
    rememberedState: {},
    props: {
        errors: {},
        panel: { locale: 'en', formattingLocale: 'en', catalogUrl: english, timezone: 'UTC' },
        auth: { user: null },
    },
}) as unknown as Page;
