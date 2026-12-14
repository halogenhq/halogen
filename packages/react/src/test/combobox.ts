import translations from '@halogenhq/core/lang/en.json';
import { http, usePage } from '@inertiajs/react';
import { act, screen } from '@testing-library/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { vi } from 'vitest';

/** Answers every request of Inertia's client with `options`. */
export function serveOptions(options: unknown) {
    const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    return request;
}

export async function checkCombobox() {
    await act(async () => {
        await checkPattern(screen.getByRole('combobox').closest('[data-slot="field"]')!, 'combobox');
    });
}

export function vietnamese() {
    vi.mocked(usePage).mockReturnValue({
        props: {
            panel: { locale: 'vi', formattingLocale: 'vi' },
            auth: { user: null },
            translations: {
                ...translations,
                'forms.fields.select.searching': 'Đang tải',
                'controls.results.one': ':count kết quả',
                'controls.results.other': ':count kết quả',
                'forms.fields.select.empty': 'Không có kết quả',
                'controls.removed': 'Đã bỏ :label',
            },
        },
    } as unknown as ReturnType<typeof usePage>);
}

export const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');
