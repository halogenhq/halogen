import { afterVisits, keepPageOnRefusal, resourceCacheTag, type Resource } from '@halogenhq/core';
import type { Page, PageProps } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { useCallback } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Write = {
    method: 'patch' | 'post';
    url: string;
    // Read as the write starts, once the visits before it end.
    data: () => Record<string, string | string[] | number | null>;
    // The page's props with the write made, which go back when the server refuses it.
    optimistic: (props: PageProps) => Partial<PageProps>;
    // Takes the page that the server answers with before it shows, with its toasts.
    onAnswer?: (page: Page) => void;
};

// What a layout of a list writes as the user moves a record in it.
export function useRecordWrite({ slug }: Resource): (write: Write) => void {
    const t = useTranslator();
    return useCallback(
        ({ method, url, data, optimistic, onAnswer }) =>
            void afterVisits().then(() =>
                router[method](url, data(), {
                    preserveScroll: true,
                    preserveState: true,
                    invalidateCacheTags: resourceCacheTag(slug),
                    optimistic,
                    onBeforeUpdate: onAnswer,
                    onHttpException: keepPageOnRefusal(t, toast),
                    onError: (errors) => toast({ status: 'danger', title: Object.values(errors)[0] ?? '' }),
                }),
            ),
        [slug, t],
    );
}
