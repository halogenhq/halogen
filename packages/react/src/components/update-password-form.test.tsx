// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { UpdatePasswordForm } from '@/components/update-password-form';

afterEach(cleanup);

it("is a section card as wide as the profile's others, its fields grouped under its title", () => {
    render(<UpdatePasswordForm />);
    const group = screen.getByRole('group', { name: 'Update password' });
    expect(group.querySelectorAll('input[type="password"]')).toHaveLength(3);
    const section = group.closest('[data-halogen-section]')!;
    expect(section.className.split(' ')).toContain('section-card');
    expect(section.closest('form')!.className, 'with no card of its own around the section').not.toContain('border');
    expect(screen.getByRole('heading', { level: 2, name: 'Update password' }).className.split(' ')).toContain(
        'section-title',
    );
});
