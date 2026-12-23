// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { UpdatePasswordForm } from '@/components/update-password-form';

afterEach(cleanup);

it('groups its fields under its title', () => {
    render(<UpdatePasswordForm />);
    const section = screen.getByRole('group', { name: 'Update password' });
    expect(section.hasAttribute('data-halogen-section')).toBe(true);
    expect(section.querySelectorAll('input[type="password"]')).toHaveLength(3);
    expect(screen.getByRole('heading', { level: 2, name: 'Update password' })).toBeTruthy();
});
