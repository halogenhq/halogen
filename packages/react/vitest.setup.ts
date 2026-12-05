import { vi } from 'vitest';
import translations from '../../crates/halogen/resources/lang/en.json';

// Components look their messages up in the page's shared catalog, which the tests render without a page. A test may
// give the page other props with `vi.mocked(usePage).mockReturnValue(..)`.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(() => ({ props: { panel: { locale: 'en' }, auth: { user: null }, translations } })),
}));
