// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { TextInputField } from '@/components/fields/text-input';
import { toast } from '@/lib/toast';
import { english } from '@/test/catalog';
import { base, classes, controlled, field } from '@/test/fields';

// A copy says so in a toast, which these tests read without a toaster.
vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

afterEach(cleanup);

describe('TextInputField', () => {
    it('reads as its value inside one quiet edge when read-only and when disabled, at full opacity (B18, U14, C3)', () => {
        const look = (component: FieldBase, disabled = false) => {
            controlled('Hello', (props) => <TextInputField component={component} {...props} />, { disabled });
            const input = screen.getByLabelText('Title');
            const box = input.closest<HTMLElement>('[data-slot="input-group"]') ?? input;
            const affixes = [...box.querySelectorAll('[data-slot="input-group-addon"]')].map(
                (affix) => affix.className,
            );
            const classes = { box: box.className, input: input.className, affixes };
            cleanup();
            return classes;
        };
        const editable = look(base);
        const readOnly = look({ ...base, readOnly: true });
        const disabled = look(base, true);
        expect(editable.box).not.toContain('border-border');
        // On the card, and in dark mode on the surface under it without the registry's translucent fill, inside the
        // field's boundary.
        expect(editable.box).toContain('bg-card');
        expect(editable.box).toContain('dark:bg-transparent');
        expect(editable.box).not.toContain('dark:bg-input/30');
        expect(editable.box).toContain('border-input');
        expect(readOnly.box).toContain('border-border');
        expect(readOnly.box).toContain('bg-transparent!');
        // Disabled looks as read-only does, its value in the foreground, with no inset slab and no fade.
        expect(disabled.box).toBe(readOnly.box);
        expect(disabled.box).toContain('text-foreground');
        expect(disabled.box.split(' ')).not.toContain('text-muted-foreground');
        expect(disabled.box).toContain('opacity-100!');
        expect(disabled.box).not.toContain('bg-inset');

        // An affixed input fades once at most, as its group, never twice.
        const affixed = look({ ...base, prefix: '/' } as FieldBase, true);
        expect(affixed.box).toContain('opacity-100!');
        expect(affixed.input).toContain('opacity-100!');
        // Its affixes' dividers take the frame's colour, as an editable field's do.
        const both = look({ ...base, prefix: '₫', suffix: 'VND' } as FieldBase, true).affixes.map((affix) =>
            affix.split(' '),
        );
        expect(both.map((affix) => affix.includes('border-border'))).toEqual([true, true]);
        expect(look({ ...base, prefix: '₫' } as FieldBase).affixes[0].split(' ')).toContain('border-input');
    });

    it('is as wide as a number, an amount of money or a short code needs, and other text spans its column', () => {
        const width = (component: FieldBase) => {
            controlled(null, (props) => <TextInputField component={component} {...props} />);
            const input = screen.getByLabelText('Title');
            const box = input.closest<HTMLElement>('[data-slot="input-group"]') ?? input;
            const shown = box.className;
            cleanup();
            return shown;
        };
        expect(width({ ...base, type: 'number', suffix: 'min' } as FieldBase)).toContain('max-w-field-number');
        expect(width({ ...base, type: 'number', currency: 'VND' } as FieldBase)).toContain('max-w-field-money');
        expect(width({ ...base, maxLength: 2 } as FieldBase)).toContain('max-w-field-code');
        expect(width(base)).not.toContain('max-w-field');
        // A narrower column narrows it too.
        expect(width({ ...base, maxLength: 2 } as FieldBase)).toContain('w-full');
    });

    it('shows the value and writes the text', () => {
        const { onChange, set } = controlled('Hello', (props) => <TextInputField component={base} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', 'Hello');
        fireEvent.change(input, { target: { value: 'Hello!' } });
        expect(onChange).toHaveBeenLastCalledWith('Hello!');
        set('Reset');
        expect(input).toHaveProperty('value', 'Reset');
    });

    it('writes null for an empty text of a nullable column', () => {
        const component = { ...base, nullable: true };
        const { onChange } = controlled('a', (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(input).toHaveProperty('value', '');
    });

    it('links its helper text and error, and takes disabled', () => {
        const component = { ...base, helperText: 'Shown in lists.' };
        controlled('', (props) => <TextInputField component={component} {...props} />, {
            ariaDescribedBy: 'title-description title-error',
            error: 'Too short.',
            disabled: true,
        });
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('aria-describedby')).toBe('title-description title-error');
        expect(input.getAttribute('aria-invalid')).toBe('true');
        expect(input).toHaveProperty('disabled', true);
        expect(document.getElementById('title-description')?.textContent).toBe('Shown in lists.');
        expect(document.getElementById('title-error')?.textContent).toBe('Too short.');
    });
});

describe('TextInputField as a password', () => {
    it('writes the plaintext and reveals it on demand', () => {
        const component = { ...base, type: 'password' as const, revealable: true };
        const { onChange } = controlled('', (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('type')).toBe('password');
        expect(input.getAttribute('autocomplete')).toBe('new-password');
        fireEvent.input(input, { target: { value: 'secret' } });
        expect(onChange).toHaveBeenLastCalledWith('secret');
        expect(input).toHaveProperty('value', 'secret');
        const toggle = screen.getByRole('button', { name: 'Show password' });
        fireEvent.click(toggle);
        expect(input.getAttribute('type')).toBe('text');
        expect(toggle.getAttribute('aria-pressed')).toBe('true');
        expect(toggle.getAttribute('type')).toBe('button');
        fireEvent.click(toggle);
        expect(input.getAttribute('type')).toBe('password');
        expect(toggle.getAttribute('aria-pressed')).toBe('false');
    });

    it('has no reveal button unless it is revealable', () => {
        const component = { ...base, type: 'password' as const };
        controlled('', (props) => <TextInputField component={component} {...props} />);
        expect(screen.queryByRole('button', { name: 'Show password' })).toBeNull();
    });
});

describe('TextInputField on a number column', () => {
    const integer = { ...base, type: 'number' as const, inputMode: 'numeric' as const };

    // As a staff member's language gives it.
    function formattingLocale(locale: string) {
        vi.mocked(usePage).mockReturnValue({
            props: { panel: { locale, catalogUrl: english, formattingLocale: locale }, auth: { user: null } },
        } as unknown as ReturnType<typeof usePage>);
    }

    afterEach(() => vi.mocked(usePage).mockRestore());

    it('writes a number, or null when empty, and steps it with the arrow keys within its bounds', () => {
        const component = { ...integer, minValue: 0, maxValue: 600, step: 5 };
        const { onChange } = controlled(3, (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '3');
        expect([input.getAttribute('type'), input.getAttribute('inputmode')]).toEqual(['text', 'numeric']);
        fireEvent.change(input, { target: { value: '12' } });
        expect(onChange).toHaveBeenLastCalledWith(12);
        fireEvent.keyDown(input, { key: 'ArrowUp' });
        expect(onChange).toHaveBeenLastCalledWith(15);
        expect(input).toHaveProperty('value', '15');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('steps a number that arrives as text, and leaves digits that a step would round', () => {
        const decimal = { ...base, type: 'number' as const, minValue: 1 };
        const { onChange, set } = controlled('12.50', (props) => <TextInputField component={decimal} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.keyDown(input, { key: 'ArrowUp' });
        expect(onChange).toHaveBeenLastCalledWith(13);
        onChange.mockClear();
        set('9007199254740993');
        fireEvent.keyDown(input, { key: 'ArrowUp' });
        expect(onChange).not.toHaveBeenCalled();
        expect(input).toHaveProperty('value', '9007199254740993');
    });

    it('keeps the text as typed, and shows a value written elsewhere', () => {
        const decimal = { ...base, type: 'number' as const, inputMode: 'decimal' as const };
        const { onChange, set } = controlled(null, (props) => <TextInputField component={decimal} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: '1.50' } });
        expect(onChange).toHaveBeenLastCalledWith(1.5);
        expect(input).toHaveProperty('value', '1.50');
        set(7);
        expect(input).toHaveProperty('value', '7');
    });

    it("reads the page's formatting locale, and writes the text that it can't read, never a zero", () => {
        formattingLocale('vi');
        const decimal = { ...base, type: 'number' as const, inputMode: 'decimal' as const };
        const { onChange, set } = controlled(null, (props) => <TextInputField component={decimal} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: '1,5' } });
        expect(onChange).toHaveBeenLastCalledWith(1.5);
        fireEvent.change(input, { target: { value: 'abc' } });
        expect(onChange).toHaveBeenLastCalledWith('abc');
        set(2.25);
        expect(input).toHaveProperty('value', '2,25');
    });

    it("writes a whole number beyond a double's exact range as its digits, and keeps showing what was typed", () => {
        formattingLocale('vi');
        const { onChange, set } = controlled(null, (props) => <TextInputField component={integer} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: '9.007.199.254.740.993' } });
        expect(onChange).toHaveBeenLastCalledWith('9007199254740993');
        expect(input).toHaveProperty('value', '9.007.199.254.740.993');
        set('9223372036854775807');
        expect(input).toHaveProperty('value', '9223372036854775807');
    });

    it("groups an amount of money in the locale, with its currency's symbol where the locale writes it", () => {
        formattingLocale('vi');
        const component = { ...integer, currency: 'VND' };
        const { onChange, set } = controlled(150000, (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '150.000');
        const group = input.closest('[data-slot=input-group]');
        expect(group?.querySelector('[data-align=inline-end]')?.textContent).toBe('₫');
        fireEvent.change(input, { target: { value: '2.500.000' } });
        expect(onChange).toHaveBeenLastCalledWith(2500000);
        expect(input).toHaveProperty('value', '2.500.000');
        fireEvent.change(input, { target: { value: '2500000' } });
        fireEvent.blur(input);
        expect(input).toHaveProperty('value', '2.500.000');
        set(2000);
        expect(input).toHaveProperty('value', '2.000');
    });

    it('groups the thousands of a money mask with its own separators whatever the locale, and writes the number', () => {
        formattingLocale('vi');
        const money = { thousands: ',', decimal: '.', precision: 0 };
        const component = { ...integer, mask: { money } };
        const { onChange, set } = controlled(150000, (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect([input.getAttribute('type'), input.getAttribute('inputmode')]).toEqual(['text', 'numeric']);
        expect(input).toHaveProperty('value', '150,000');
        fireEvent.change(input, { target: { value: '1250000' } });
        expect(onChange).toHaveBeenLastCalledWith(1250000);
        fireEvent.blur(input);
        expect(input).toHaveProperty('value', '1,250,000');
        fireEvent.change(input, { target: { value: '9007199254740993' } });
        expect(onChange).toHaveBeenLastCalledWith('9007199254740993');
        fireEvent.blur(input);
        expect(input).toHaveProperty('value', '9,007,199,254,740,993');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
        set(2000);
        expect(input).toHaveProperty('value', '2,000');
    });

    it('puts the symbol before the amount where the locale writes it there', () => {
        const component = { ...integer, currency: 'VND' };
        controlled(2500000, (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2,500,000');
        const group = input.closest('[data-slot=input-group]');
        expect(group?.querySelector('[data-align=inline-start]')?.textContent).toBe('₫');
    });
});

describe("TextInputField's details", () => {
    it("types a pattern mask's fixed characters and drops what its slots don't take", () => {
        const component = { ...base, mask: { pattern: 'ISSN 9999-9999' } };
        const { onChange } = controlled('', (props) => <TextInputField component={component} {...props} />);
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: '1234x5678' } });
        expect(onChange).toHaveBeenLastCalledWith('ISSN 1234-5678');
    });

    it('offers its suggestions, capitalizes as it asks, and fills in what the browser knows', () => {
        const component = {
            ...base,
            datalist: ['Hà Nội', 'Đà Nẵng'],
            autocapitalize: 'words' as const,
            autocomplete: 'address-level2' as const,
        };
        controlled('', (props) => <TextInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('autocapitalize')).toBe('words');
        expect(input.getAttribute('autocomplete')).toBe('address-level2');
        const list = document.getElementById(input.getAttribute('list') ?? '');
        expect([...(list?.querySelectorAll('option') ?? [])].map((option) => option.value)).toEqual([
            'Hà Nội',
            'Đà Nẵng',
        ]);
    });

    it('copies its value with the button after it, which an empty input leaves out', async () => {
        const writeText = vi.fn(async () => {});
        Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
        const component = { ...base, copyable: true };
        const { set } = controlled('hlg_123', (props) => <TextInputField component={component} {...props} />);
        const copy = screen.getByRole('button', { name: 'Copy Title' });
        fireEvent.click(copy);
        await waitFor(() =>
            expect(toast).toHaveBeenCalledWith({ status: 'success', title: 'Copied to the clipboard' }),
        );
        expect(writeText).toHaveBeenCalledWith('hlg_123');
        const input = screen.getByLabelText('Title');
        set('');
        expect(screen.queryByRole('button', { name: 'Copy Title' })).toBeNull();
        expect(screen.getByLabelText('Title')).toBe(input);
    });

    it('shows a text prefix and suffix on muted add-ons', () => {
        const component = { ...base, prefix: 'theforge.test/', suffix: '.html' };
        controlled('', (props) => <TextInputField component={component} {...props} />);
        expect(screen.getByText('theforge.test/').closest('[data-slot="input-group-addon"]')?.className).toContain(
            'bg-inset',
        );
        expect(screen.getByText('.html').closest('[data-slot="input-group-addon"]')?.className).toContain('bg-inset');
    });
});

describe("a field's control takes the density's height", () => {
    it('as a text input, with or without an affix', () => {
        field('Hello', (props) => <TextInputField component={base} {...props} />);
        expect(classes(screen.getByLabelText('Title'))).toContain('h-control');
        cleanup();
        field('Hello', (props) => <TextInputField component={{ ...base, prefix: '/' } as FieldBase} {...props} />);
        expect(classes(screen.getByLabelText('Title').closest('[data-slot="input-group"]'))).toContain('h-control');
    });
});
