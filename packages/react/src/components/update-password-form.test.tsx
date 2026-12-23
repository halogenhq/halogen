// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { UpdatePasswordForm } from '@/components/update-password-form';

afterEach(cleanup);

it("is a section card as wide as the profile's others, its fields grouped under its title", () => {
    render(<UpdatePasswordForm />);
    const section = screen.getByRole('group', { name: 'Update password' });
    expect(section.hasAttribute('data-halogen-section')).toBe(true);
    expect(section.querySelectorAll('input[type="password"]')).toHaveLength(3);
    expect(section.className.split(' ')).toContain('section-card');
    expect(section.querySelector('.section-aside'), "beside its heading, as the profile's sections are").not.toBeNull();
    expect(section.closest('form')!.className, 'with no card of its own around the section').not.toContain('border');
    expect(screen.getByRole('heading', { level: 2, name: 'Update password' }).classList).toContain(
        'text-base font-medium',
    );
});
