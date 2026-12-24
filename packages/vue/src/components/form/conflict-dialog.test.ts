// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { draw } from '@/test/draw';
import { expect, it } from 'vitest';
import { h } from 'vue';
import ConflictDialog from '@/components/form/conflict-dialog.vue';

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
    draw(() => h(ConflictDialog, { conflicts: [conflict], onResolve: () => {}, onDismiss: () => {} }));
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
    draw(() => h(ConflictDialog, { conflicts: [conflict], onResolve: () => {}, onDismiss: () => {} }));
    expect(screen.getByText('Akan (ak)')).toBeTruthy();
    expect(screen.getByText('Akan (tw)')).toBeTruthy();
});
