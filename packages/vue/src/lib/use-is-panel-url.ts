import { isPanelUrl } from '@halogenhq/core';
import { usePanel } from '@/lib/panel-context';
import { useIsHydrated } from '@/lib/use-hydrated';

// Whether an Inertia visit can follow a URL (`isPanelUrl`). The server doesn't know the page's origin, so a full URL is
// a plain link until the page has hydrated, whose markup differs from a visit's.
export function useIsPanelUrl(): (url: string) => boolean {
    const panel = usePanel();
    const hydrated = useIsHydrated();
    return (url) => (hydrated.value || url.startsWith('/')) && isPanelUrl(url, panel.value.path);
}
