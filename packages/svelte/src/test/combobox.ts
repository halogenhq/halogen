import { http } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { checkPattern } from '@ui-sdk/core/testing';
import { tick } from 'svelte';
import { vi } from 'vitest';
import { catalogOf } from '@/test/catalog';
import { act, showPage } from '@/test/draw.svelte';

// Answers every request of Inertia's client.
export function serveOptions(options: unknown) {
    const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    return request;
}

export async function checkCombobox() {
    // UI SDK names the trigger by a label of its own until it knows that it has none.
    await tick();
    await act(async () => {
        await checkPattern(screen.getByRole('combobox').closest('[data-slot="field"]')!, 'combobox');
    });
}

export function vietnamese() {
    showPage('/admin', {
        panel: {
            locale: 'vi',
            formattingLocale: 'vi',
            catalogUrl: catalogOf({
                'forms.fields.select.searching': 'Đang tải',
                'controls.results.one': ':count kết quả',
                'controls.results.other': ':count kết quả',
                'forms.fields.select.empty': 'Không có kết quả',
                'controls.removed': 'Đã bỏ :label',
            }),
        },
    });
}

export const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');
