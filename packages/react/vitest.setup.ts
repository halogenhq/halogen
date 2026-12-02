import { vi } from 'vitest';
import translations from '../../crates/halogen/resources/lang/en.json';

// Components look their messages up in the page's shared catalog, which the tests render without a page.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en' }, translations } }),
}));
