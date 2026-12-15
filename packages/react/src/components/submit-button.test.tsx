// @vitest-environment jsdom
import { colorClass } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { SubmitButton } from '@/components/submit-button';

afterEach(cleanup);

describe('SubmitButton', () => {
    it('submits its form, and is neither busy nor disabled while it waits for nothing', () => {
        render(<SubmitButton>Save</SubmitButton>);
        const button = screen.getByRole('button', { name: 'Save' });
        expect(button.getAttribute('type')).toBe('submit');
        expect(button.hasAttribute('aria-busy')).toBe(false);
        expect(button.querySelector('svg')).toBeNull();
    });

    it('stays focusable and named while pending, with a spinner over its unseen label', () => {
        render(<SubmitButton pending>Save</SubmitButton>);
        const button = screen.getByRole('button', { name: 'Save' });
        expect(button.getAttribute('aria-busy')).toBe('true');
        expect(button.getAttribute('aria-disabled')).toBe('true');
        expect(button.hasAttribute('disabled')).toBe(false);
        expect(button.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
        expect(screen.getByText('Save').className).toContain('opacity-0');
    });

    // P72 audit: the registry clips a fill inside its transparent border, 2 px short of an outlined neighbour.
    it('fills to its edge as the primary solid, and leaves an outlined variant alone', () => {
        render(
            <>
                <SubmitButton>Save</SubmitButton>
                <SubmitButton variant="outline">Save draft</SubmitButton>
                <SubmitButton className={colorClass('danger', 'solid')}>Delete</SubmitButton>
            </>,
        );
        const classes = (name: string) => screen.getByRole('button', { name }).className.split(' ');
        expect(classes('Save')).toEqual(expect.arrayContaining(['border-(--tone)', 'bg-(--tone)', 'color-primary']));
        expect(classes('Save draft')).not.toContain('color-primary');
        expect(classes('Delete')).toEqual(expect.arrayContaining(['border-(--tone)', 'bg-(--tone)', 'color-danger']));
        expect(classes('Delete')).not.toContain('color-primary');
    });

    it("takes the fields' height in every density, in place of the registry's", () => {
        render(<SubmitButton>Save</SubmitButton>);
        const classes = screen.getByRole('button', { name: 'Save' }).className.split(' ');
        expect(classes).toContain('h-control');
        expect(classes).not.toContain('h-8');
    });
});
