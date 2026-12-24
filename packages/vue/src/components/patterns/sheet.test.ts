// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { afterEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import SheetContent from '@/components/patterns/sheet.vue';
import { Sheet, SheetTitle } from '@/components/ui/sheet';
import { catalogOf } from '@/test/catalog';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

it("names a sheet's close button in the panel's language (UX-057)", async () => {
    showPage('/admin', { panel: { locale: 'vi', catalogUrl: catalogOf({ 'layout.close': 'Đóng' }) } });
    await render(() =>
        h(Sheet, { open: true }, () => h(SheetContent, null, () => h(SheetTitle, null, () => 'Thông báo'))),
    );
    expect(screen.getByRole('button', { name: 'Đóng' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Close' })).toBeNull();
});
