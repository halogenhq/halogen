// @vitest-environment jsdom
import { usePage } from '@inertiajs/react';
import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { catalogOf } from '@/test/catalog';

afterEach(() => {
    cleanup();
    vi.mocked(usePage).mockReset();
});

describe('useListAnnouncement', () => {
    it("words what a list announces in the panel's language", () => {
        vi.mocked(usePage).mockReturnValue({
            props: {
                panel: {
                    locale: 'vi',
                    catalogUrl: catalogOf({
                        'controls.pending': 'Đang tải',
                        'controls.results.one': ':count kết quả',
                        'controls.results.other': ':count kết quả',
                        'controls.no_results': 'Không có kết quả',
                        'controls.removed': 'Đã bỏ :label',
                    }),
                    formattingLocale: 'vi',
                },
                auth: { user: null },
            },
        } as unknown as ReturnType<typeof usePage>);
        const announce = renderHook(() => useListAnnouncement()).result.current;
        expect(announce({ type: 'results', count: 3, query: 'ha', loading: false })).toBe('3 kết quả');
        expect(announce({ type: 'results', count: 1, query: 'ha', loading: false })).toBe('1 kết quả');
        expect(announce({ type: 'results', count: 0, query: 'zz', loading: false })).toBe('Không có kết quả');
        expect(announce({ type: 'results', count: 0, query: 'ha', loading: true })).toBe('Đang tải');
        expect(announce({ type: 'removed', label: 'Rust' })).toBe('Đã bỏ Rust');
    });

    it("counts in English with the catalog's plural forms", () => {
        const announce = renderHook(() => useListAnnouncement()).result.current;
        expect(announce({ type: 'results', count: 1, query: 'ru', loading: false })).toBe('1 result');
        expect(announce({ type: 'results', count: 2, query: 'ru', loading: false })).toBe('2 results');
        expect(announce({ type: 'removed', label: 'Rust' })).toBe('Rust removed');
    });
});
