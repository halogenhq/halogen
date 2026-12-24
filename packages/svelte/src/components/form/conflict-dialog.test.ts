// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';

import { draw } from '@/test/draw.svelte';
import { expect, it } from 'vitest';
import { part } from '@/test/parts';
import ConflictDialog from '@/components/form/conflict-dialog.svelte';

it('names the codes that the two saves chose', () => {
    const conflict = {
        field: {
            component: 'Select' as const,
            name: 'country_code',
            label: 'Country',
            required: false,
            optionsSource: { kind: 'country' as const, codes: ['VN', 'SG'] },
        },
        mine: 'VN',
        theirs: 'SG',
    };
    draw(() => part(ConflictDialog, { conflicts: [conflict], onResolve: () => {}, onDismiss: () => {} }));
    expect(screen.getByText('Vietnam')).toBeTruthy();
    expect(screen.getByText('Singapore')).toBeTruthy();
});

it('tells apart two codes of one name', () => {
    const conflict = {
        field: {
            component: 'Select' as const,
            name: 'locale',
            label: 'Language',
            required: false,
            optionsSource: { kind: 'language' as const, codes: ['ak', 'tw'] },
        },
        mine: 'ak',
        theirs: 'tw',
    };
    draw(() => part(ConflictDialog, { conflicts: [conflict], onResolve: () => {}, onDismiss: () => {} }));
    expect(screen.getByText('Akan (ak)')).toBeTruthy();
    expect(screen.getByText('Akan (tw)')).toBeTruthy();
});
