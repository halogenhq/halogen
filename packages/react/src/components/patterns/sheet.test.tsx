// @vitest-environment jsdom
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import translations from '../../../../../crates/halogen/resources/lang/en.json';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetTitle } from '@/components/ui/sheet';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

it("names a sheet's close button in the panel's language (UX-057)", () => {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { locale: 'vi' }, translations: { ...translations, 'layout.close': 'Đóng' } },
    } as unknown as ReturnType<typeof usePage>);
    render(
        <Sheet open>
            <SheetContent>
                <SheetTitle>Thông báo</SheetTitle>
            </SheetContent>
        </Sheet>,
    );
    expect(screen.getByRole('button', { name: 'Đóng' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Close' })).toBeNull();
});
