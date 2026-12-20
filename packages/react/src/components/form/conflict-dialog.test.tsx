// @vitest-environment jsdom
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';
import { ConflictDialog } from '@/components/form/conflict-dialog';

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
    render(<ConflictDialog conflicts={[conflict]} onResolve={() => {}} onDismiss={() => {}} />);
    expect(screen.getByText('Vietnam')).toBeTruthy();
    expect(screen.getByText('Singapore')).toBeTruthy();
});
