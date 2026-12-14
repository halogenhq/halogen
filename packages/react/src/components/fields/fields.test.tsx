// @vitest-environment jsdom
import type { FieldBase, FieldProps, MarkdownEditor, RichEditor, Select, SelectOption } from '@halogenhq/core';
import { EditorView } from '@codemirror/view';
import type { FormDataConvertible } from '@inertiajs/core';
import type { Editor } from '@tiptap/react';
import { http, usePage } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState, type ReactElement } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { CheckboxField } from '@/components/fields/checkbox';
import { CheckboxListField } from '@/components/fields/checkbox-list';
import { ColorPickerField } from '@/components/fields/color-picker';
import { CodeEditorField } from '@/components/fields/code-editor';
import { DateRangePickerField } from '@/components/fields/date-range-picker';
import { DateTimePickerField } from '@/components/fields/date-time-picker';
import { accepted } from '@/components/fields/file-drop-zone';
import { FileUploadField } from '@/components/fields/file-upload';
import { KeyValueField } from '@/components/fields/key-value';
import { MarkdownEditorField, markdownEdit, renderMarkdown } from '@/components/fields/markdown-editor';
import { OneTimeCodeInputField } from '@/components/fields/one-time-code-input';
import { RadioField } from '@/components/fields/radio';
import { RichEditorField, toContent } from '@/components/fields/rich-editor';
import { SelectField } from '@/components/fields/select';
import { SliderField } from '@/components/fields/slider';
import { TagsInputField } from '@/components/fields/tags-input';
import { TextInputField } from '@/components/fields/text-input';
import { TextareaField } from '@/components/fields/textarea';
import { TimePickerField } from '@/components/fields/time-picker';
import { ToggleField } from '@/components/fields/toggle';
import { ToggleButtonsField } from '@/components/fields/toggle-buttons';
import { toast } from '@/lib/toast';

// A copy says so in a toast, which these tests read without a toaster.
vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

afterEach(cleanup);

const base: FieldBase = { name: 'title', label: 'Title', required: false };

/** A picker that shows the browser's own input. */
const picker = { ...base, inputWidth: '10rem' };
const native = { ...picker, native: true };

const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

type Contract = Omit<FieldProps<unknown>, 'component'>;

/**
 * Renders a field over a value in React state, as the form store holds it. `onChange` records what the field
 * writes, and `set` writes a value from elsewhere, as a reset does.
 */
function controlled(
    initial: FormDataConvertible,
    field: (props: Contract) => ReactElement,
    extra: Partial<Contract> = {},
) {
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    let set: (value: FormDataConvertible) => void = () => {};
    function Store() {
        const [value, setValue] = useState(initial);
        set = setValue;
        const write = (next: FormDataConvertible) => {
            onChange(next);
            setValue(next);
        };
        return field({ value, onChange: write, id: 'title', disabled: false, ...extra });
    }
    render(<Store />);
    return { onChange, set: (value: FormDataConvertible) => act(() => set(value)) };
}

describe('TextInputField', () => {
    it('reads as text when read-only and when disabled, at full opacity on the surface under it (B18, U14)', () => {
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
        expect(editable.box).not.toContain('border-dashed');
        // On the card, and in dark mode on the surface under it without the registry's translucent fill, inside the
        // field's boundary.
        expect(editable.box).toContain('bg-card');
        expect(editable.box).toContain('dark:bg-transparent');
        expect(editable.box).not.toContain('dark:bg-input/30');
        expect(editable.box).toContain('border-input');
        expect(readOnly.box).toContain('border-dashed');
        expect(readOnly.box).toContain('bg-transparent!');
        // Disabled is muted text on a hairline, with no inset slab and no fade.
        expect(disabled.box).toContain('bg-transparent!');
        expect(disabled.box).toContain('border-border');
        expect(disabled.box).toContain('text-muted-foreground');
        expect(disabled.box).toContain('opacity-100!');
        expect(disabled.box).not.toContain('bg-inset');
        expect(disabled.box).not.toContain('border-dashed');

        // An affixed input fades once at most, as its group, never twice.
        const affixed = look({ ...base, prefix: '/' } as FieldBase, true);
        expect(affixed.box).toContain('opacity-100!');
        expect(affixed.input).toContain('opacity-100!');
        // Its affixes' dividers take the disabled frame's hairline.
        const both = look({ ...base, prefix: '₫', suffix: 'VND' } as FieldBase, true).affixes.map((affix) =>
            affix.split(' '),
        );
        expect(both.map((affix) => affix.includes('border-border') && !affix.includes('border-input'))).toEqual([
            true,
            true,
        ]);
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

describe("a field's label and helper text", () => {
    it('marks a required field beside its label, for sight and for screen readers alike', () => {
        controlled('', (props) => <TextInputField component={{ ...base, required: true }} {...props} />);
        const input = screen.getByLabelText('Title', { exact: true });
        expect(input).toHaveProperty('required', true);
        const label = document.querySelector('label[for="title"]')!;
        const mark = label.nextElementSibling!;
        expect(mark.getAttribute('aria-hidden')).toBe('true');
        expect(mark.textContent).toBe('*');
        expect(mark.nextElementSibling?.className).toContain('sr-only');
        expect(mark.nextElementSibling?.textContent).toBe('required');
    });

    it('leaves the mark out when the field opts out, and of an optional field', () => {
        controlled('', (props) => (
            <TextInputField component={{ ...base, required: true, withoutRequiredMark: true }} {...props} />
        ));
        expect(screen.queryByText('*')).toBeNull();
        cleanup();
        controlled('', (props) => <TextInputField component={base} {...props} />);
        expect(screen.queryByText('*')).toBeNull();
    });

    it("shows the server's HTML for a Markdown hint and helper text, in the hint's color", () => {
        const component = {
            ...base,
            hintHtml: 'Starts with <code>https://</code>',
            hintColor: 'warning' as const,
            helperTextHtml: 'See <a href="https://theforge.test/style">the style guide</a>.',
        };
        controlled('', (props) => <TextInputField component={component} {...props} />);
        const hint = document.getElementById('title-hint')!;
        expect(hint.querySelector('code')?.textContent).toBe('https://');
        expect(hint.className).toContain('text-warning-text');
        const description = document.getElementById('title-description')!;
        expect(description.querySelector('a')?.getAttribute('href')).toBe('https://theforge.test/style');
    });

    // A hint held to one line's height spilt over the control once a phone wrapped it, pushed to the row's end.
    it('wraps a hint that its label leaves no room for under the label, from its start, growing the row', () => {
        controlled('', (props) => <TextInputField component={{ ...base, hint: 'Follows the name' }} {...props} />);
        const note = document.getElementById('title-hint')!.parentElement!;
        const row = note.parentElement!;
        expect(row.className.split(' ')).toEqual(expect.arrayContaining(['flex-wrap', 'justify-between']));
        expect(note.className.split(' ')).toEqual(expect.arrayContaining(['flex-wrap', 'min-h-5']));
        expect(note.className.split(' ')).not.toContain('ms-auto');
        expect(note.className.split(' ')).not.toContain('h-5');
        expect(row.firstElementChild!.querySelector('label')?.textContent).toBe('Title');
    });

    it("gives the hint's icon a tooltip that the keyboard reaches", async () => {
        const component = { ...base, hintIcon: 'info' as const, hintIconTooltip: 'Shown in search results.' };
        controlled('', (props) => <TextInputField component={component} {...props} />);
        const trigger = document.getElementById('title-hint')!.querySelector('button')!;
        fireEvent.focus(trigger);
        expect(await screen.findByText('Shown in search results.')).toBeTruthy();
    });

    it('shows its slots after the label and under the input, and counts the characters it holds', () => {
        const component = {
            ...base,
            maxLength: 10,
            afterLabel: [{ type: 'text' as const, text: 'Public', icon: 'globe' as const }],
            belowContent: [{ type: 'characterCount' as const }],
        };
        const { set } = controlled('Rust', (props) => <TextInputField component={component} {...props} />);
        expect(screen.getByText('Public')).toBeTruthy();
        expect(screen.getByText('4 / 10')).toBeTruthy();
        set('Rust and Laravel');
        const count = screen.getByText('16 / 10');
        expect(count.className).toContain('text-danger-text');
    });
});

describe('TextareaField', () => {
    it('shows the value and writes the text, or null when a nullable column is cleared', () => {
        const component = { ...base, nullable: true };
        const { onChange } = controlled('Body', (props) => <TextareaField component={component} {...props} />);
        const textarea = screen.getByLabelText('Title');
        expect(textarea).toHaveProperty('value', 'Body');
        fireEvent.change(textarea, { target: { value: 'Body text' } });
        expect(onChange).toHaveBeenLastCalledWith('Body text');
        fireEvent.change(textarea, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('takes its width in characters and keeps Grammarly out when it asks', () => {
        const component = { ...base, cols: 60, disableGrammarly: true };
        controlled('', (props) => <TextareaField component={component} {...props} />);
        const textarea = screen.getByLabelText('Title');
        expect(textarea.getAttribute('cols')).toBe('60');
        expect(textarea.getAttribute('data-gramm')).toBe('false');
        expect(textarea.getAttribute('data-enable-grammarly')).toBe('false');
    });
});

describe('OneTimeCodeInputField', () => {
    it('shows a slot per digit, asks for a received code, and writes the digits alone', () => {
        const component = { ...base, length: 4, nullable: true };
        const { onChange } = controlled('', (props) => <OneTimeCodeInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('autocomplete')).toBe('one-time-code');
        expect(input.getAttribute('inputmode')).toBe('numeric');
        expect(document.querySelectorAll('[data-slot="otp-input-slot"]')).toHaveLength(4);
        fireEvent.input(input, { target: { value: '12a' } });
        expect(onChange).not.toHaveBeenCalled();
        fireEvent.input(input, { target: { value: '123' } });
        expect(onChange).toHaveBeenLastCalledWith('123');
        fireEvent.input(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('submits its form once every digit is in, when it asks to', async () => {
        const submit = vi.fn((event: Event) => event.preventDefault());
        const component = { ...base, length: 6, submitOnCompletion: true };
        controlled('', (props) => (
            <form onSubmit={(event) => submit(event.nativeEvent)}>
                <OneTimeCodeInputField component={component} {...props} />
            </form>
        ));
        const input = screen.getByLabelText('Title');
        fireEvent.input(input, { target: { value: '12345' } });
        expect(submit).not.toHaveBeenCalled();
        fireEvent.input(input, { target: { value: '123456' } });
        await waitFor(() => expect(submit).toHaveBeenCalledOnce());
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

    /** Gives the page the formatting locale `locale`, as a staff member's language does. */
    function formattingLocale(locale: string) {
        vi.mocked(usePage).mockReturnValue({
            props: { panel: { locale, formattingLocale: locale }, auth: { user: null }, translations: {} },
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

    it('copies its value with the button after it, which an empty input disables', async () => {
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
        set('');
        expect(copy).toHaveProperty('disabled', true);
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

describe('ToggleField', () => {
    it('shows the value and writes a boolean, with its label beside it', () => {
        const component = { ...base, onIcon: 'eye' as const, offIcon: 'eye-off' as const, onColor: 'success' as const };
        const { onChange } = controlled(false, (props) => <ToggleField component={component} {...props} />);
        const toggle = screen.getByRole('switch');
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('horizontal');
        fireEvent.click(toggle);
        expect(onChange).toHaveBeenLastCalledWith(true);
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        expect(toggle.className).toContain('data-checked:bg-success');
        expect(document.querySelector('[data-slot="toggle-icon"]')?.className).toContain('end-1');
    });

    it('puts its label above the switch when it is not inline', () => {
        const component = { ...base, inline: false };
        controlled(true, (props) => <ToggleField component={component} {...props} />);
        const toggle = screen.getByRole('switch');
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('vertical');
        expect(document.querySelector('[data-slot="toggle-icon"]')).toBeNull();
    });

    it('is required when it must be accepted', () => {
        controlled(false, (props) => <ToggleField component={{ ...base, accepted: true }} {...props} />);
        expect(screen.getByRole('switch').getAttribute('aria-required')).toBe('true');
    });
});

describe('CheckboxField', () => {
    it('shows the value and writes a boolean', () => {
        const { onChange } = controlled(true, (props) => <CheckboxField component={base} {...props} />);
        const checkbox = screen.getByRole('checkbox');
        expect(checkbox.getAttribute('aria-checked')).toBe('true');
        fireEvent.click(checkbox);
        expect(onChange).toHaveBeenLastCalledWith(false);
        expect(checkbox.getAttribute('aria-checked')).toBe('false');
    });
});

describe('CheckboxListField', () => {
    const list = { ...base, name: 'tags', options, bulkToggleable: true };

    afterEach(() => vi.restoreAllMocks());

    it('checks the values and writes the list of the checked options', () => {
        const { onChange } = controlled(['draft'], (props) => (
            <CheckboxListField component={list} optionsUrl="/admin/posts" {...props} />
        ));
        const [draft, published] = screen.getAllByRole('checkbox');
        expect(draft.getAttribute('aria-checked')).toBe('true');
        expect(screen.getByRole('checkbox', { name: 'Draft' })).toBe(draft);
        expect(document.getElementById('title')).not.toBeNull();
        fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        fireEvent.click(draft);
        expect(onChange).toHaveBeenLastCalledWith(['published']);
    });

    it('checks or unchecks every option at once, keeping a value that no option shows', () => {
        const { onChange } = controlled(['hidden', 'draft'], (props) => (
            <CheckboxListField component={list} optionsUrl="/admin/posts" {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Select all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden', 'draft', 'published']);
        fireEvent.click(screen.getByRole('button', { name: 'Deselect all' }));
        expect(onChange).toHaveBeenLastCalledWith(['hidden']);
    });

    it('describes its options, filters them by a search, and keeps a disabled or an extra one unchecked', () => {
        const component = {
            ...base,
            name: 'audiences',
            options: [...options, { value: 'archived', label: 'Archived' }],
            searchable: true,
            descriptions: { published: 'Readers can see it.' },
            disabledOptions: ['archived'],
            maxItems: 2,
        };
        const { onChange } = controlled(['draft'], (props) => (
            <CheckboxListField component={component} optionsUrl="/admin/posts" {...props} />
        ));
        const published = screen.getByRole('checkbox', { name: 'Published' });
        expect(document.getElementById(published.getAttribute('aria-describedby') ?? '')?.textContent).toBe(
            'Readers can see it.',
        );
        expect(screen.getByRole('checkbox', { name: 'Archived' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(published);
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        fireEvent.change(screen.getByRole('searchbox', { name: 'Search Title' }), { target: { value: 'pub' } });
        expect(screen.getAllByRole('checkbox').map((checkbox) => checkbox.getAttribute('aria-checked'))).toEqual([
            'true',
        ]);
        fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'zzz' } });
        expect(screen.getByRole('status').textContent).toBe('No options match.');
    });

    it("loads a relationship's records from the field-options endpoint", async () => {
        const request = vi.fn(async ({ url }: { url: string }) => ({
            data: JSON.stringify(url.endsWith('/fields/tags/options') ? options : []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const related = { ...base, name: 'tags', relationship: { titleAttribute: 'name' } };
        const { onChange } = controlled([], (props) => (
            <CheckboxListField component={related} optionsUrl="/admin/posts" {...props} />
        ));
        fireEvent.click(await screen.findByRole('checkbox', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['published']);
        expect(request).toHaveBeenCalledTimes(1);
    });

    it("loads a relationship's records only once the save in flight has finished", async () => {
        const visit = (name: 'start' | 'finish') =>
            document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'post' } } }));
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const related = { ...base, name: 'tags', relationship: { titleAttribute: 'name' } };
        visit('start');
        controlled([], (props) => <CheckboxListField component={related} optionsUrl="/admin/posts" {...props} />);
        await act(() => Promise.resolve());
        expect(request).not.toHaveBeenCalled();
        visit('finish');
        expect(await screen.findByRole('checkbox', { name: 'Published' })).toBeTruthy();
        expect(request).toHaveBeenCalledTimes(1);
    });
});

describe('DateTimePickerField', () => {
    // Seconds other than `00`, which the input's value would leave out.
    const local = '2026-12-02T10:30:15';

    it('shows an instant in local time and writes it in UTC, or null when empty', () => {
        const { onChange } = controlled(null, (props) => <DateTimePickerField component={native} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '');
        expect(input.classList).toContain('max-w-field-date-time');
        fireEvent.change(input, { target: { value: local } });
        expect(onChange).toHaveBeenLastCalledWith(new Date(local).toISOString());
        expect(input).toHaveProperty('value', local);
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('draws a disabled date and time as a disabled text input, muted on the surface under them', () => {
        controlled(null, (props) => <DateTimePickerField component={picker} {...props} />, { disabled: true });
        for (const control of [screen.getByLabelText('Title'), screen.getByRole('group', { name: 'Time of Title' })]) {
            expect(control.className.split(' ')).toEqual(
                expect.arrayContaining(['bg-transparent!', 'text-muted-foreground', 'opacity-100!']),
            );
            expect(control.className.split(' ')).not.toContain('bg-card');
        }
    });

    it('shows a value written elsewhere', () => {
        const { set } = controlled(new Date(local).toISOString(), (props) => (
            <DateTimePickerField component={native} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', local);
        set(new Date('2027-01-05T08:00:30').toISOString());
        expect(input).toHaveProperty('value', '2027-01-05T08:00:30');
    });

    it('writes a date without a time as it is, or null when empty, within its bounds', () => {
        const component = { ...native, withoutTime: true, minDate: '2026-01-01', maxDate: '2026-12-31' };
        const { onChange } = controlled('2026-12-02', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('type')).toBe('date');
        // As wide as a typed date, the schema's `inputWidth`, rather than its column.
        expect(input.className).toContain('max-w-(--input-width)');
        expect(input.parentElement!.style.getPropertyValue('--input-width')).toBe('10rem');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual(['2026-01-01', '2026-12-31']);
        expect(input).toHaveProperty('value', '2026-12-02');
        fireEvent.change(input, { target: { value: '2026-12-04' } });
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it("shows an instant in the field's time zone, without seconds when it asks", () => {
        const component = { ...native, timezone: 'Asia/Ho_Chi_Minh', withoutSeconds: true };
        const { onChange } = controlled('2026-12-02T03:30:15Z', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2026-12-02T10:30');
        expect(input.getAttribute('step')).toBe('60');
        expect(screen.getByText('GMT+7').getAttribute('title')).toBe('Asia/Ho_Chi_Minh');
        fireEvent.change(input, { target: { value: '2026-12-02T11:00' } });
        expect(onChange).toHaveBeenLastCalledWith('2026-12-02T04:00:00.000Z');
    });

    it("writes a wall time at the zone's offset on its date, across daylight saving", () => {
        const component = { ...native, timezone: 'America/New_York' };
        const { onChange } = controlled(null, (props) => <DateTimePickerField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: '2026-03-08T03:30:00' } });
        expect(onChange).toHaveBeenLastCalledWith('2026-03-08T07:30:00.000Z');
        fireEvent.change(input, { target: { value: '2026-11-01T12:00:00' } });
        expect(onChange).toHaveBeenLastCalledWith('2026-11-01T17:00:00.000Z');
    });

    it('bounds an instant by the start and the end of its dates in the zone it shows', () => {
        const component = { ...native, timezone: 'Asia/Ho_Chi_Minh', minDate: '2026-01-01', maxDate: '2026-12-31' };
        controlled(null, (props) => <DateTimePickerField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual([
            '2026-01-01T00:00:00',
            '2026-12-31T23:59:59',
        ]);
    });

    it('writes a wall time as it is, without a time zone, within the bounds of its own dates', () => {
        const component = { ...native, withoutTimezone: true, minDate: '2026-01-01', maxDate: '2026-12-31' };
        const { onChange } = controlled('2026-12-02T10:30:15', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2026-12-02T10:30:15');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual([
            '2026-01-01T00:00:00',
            '2026-12-31T23:59:59',
        ]);
        expect(screen.queryByText(/GMT/)).toBeNull();
        fireEvent.change(input, { target: { value: '2026-12-04T18:30' } });
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04T18:30');
    });
});

describe('DateTimePickerField, designed', () => {
    /** Types `text` into the date's input and commits it with Enter. */
    function typeDate(text: string) {
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: text } });
        fireEvent.keyDown(input, { key: 'Enter' });
    }

    it("writes a typed date at midnight in the field's zone until a time is picked, beside the zone's offset", () => {
        const component = { ...picker, timezone: 'Asia/Ho_Chi_Minh' };
        const { onChange } = controlled(null, (props) => <DateTimePickerField component={component} {...props} />);
        typeDate('2026-12-02');
        expect(onChange).toHaveBeenLastCalledWith('2026-12-01T17:00:00.000Z');
        expect(screen.getByRole('group', { name: 'Time of Title' })).toBeTruthy();
        expect(screen.getByText('GMT+7').getAttribute('title')).toBe('Asia/Ho_Chi_Minh');
        expect(screen.getByLabelText('Title').getAttribute('aria-describedby')).toBe('title-time-zone');
    });

    it('picks a date in the calendar, which opens on the stored month and offers no disabled date', async () => {
        const component = { ...picker, withoutTime: true, disabledDates: ['2026-12-25'], firstDayOfWeek: 1 };
        const { onChange } = controlled('2026-12-02', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Title' }));
        const grid = await screen.findByRole('grid', { name: 'December 2026' });
        expect(grid.querySelector('[role="columnheader"]')?.getAttribute('aria-label') ?? grid.textContent).toMatch(
            /^Mo/,
        );
        expect(screen.getByRole('gridcell', { name: /December 25, 2026/ }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(screen.getByRole('gridcell', { name: /December 4, 2026/ }));
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04');
    });

    it('opens an empty calendar on its default focused date', async () => {
        const component = { ...picker, withoutTime: true, defaultFocusedDate: '2027-03-15' };
        controlled(null, (props) => <DateTimePickerField component={component} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Title' }));
        expect(await screen.findByRole('grid', { name: 'March 2027' })).toBeTruthy();
    });

    it("lists the times that its minutes step allows on the locale's clock and writes the one picked, as a wall time", async () => {
        const component = { ...picker, withoutTimezone: true, withoutSeconds: true, minutesStep: 15 };
        const { onChange } = controlled('2026-12-02T10:30:00', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        const time = screen.getByRole('combobox', { name: 'Time of Title' });
        expect(time.textContent).toMatch(/^10:30\sAM$/);
        fireEvent.click(time);
        const times = await screen.findAllByRole('option');
        expect(times).toHaveLength(96);
        expect(times.slice(0, 3).map((option) => option.textContent?.replace(/\s/g, ' '))).toEqual([
            '12:00 AM',
            '12:15 AM',
            '12:30 AM',
        ]);
        fireEvent.click(screen.getByRole('option', { name: /^06:45\sPM$/ }));
        expect(onChange).toHaveBeenLastCalledWith('2026-12-02T18:45:00');
        await act(async () => {
            await checkPattern(time.closest('[data-slot="field"]')!, 'combobox');
        });
    });

    it('clears to null', () => {
        const component = { ...picker, withoutTime: true };
        const { onChange } = controlled('2026-12-02', (props) => (
            <DateTimePickerField component={component} {...props} />
        ));
        typeDate('');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });
});

describe('RadioField', () => {
    it('checks the value and writes the chosen option', () => {
        const component = { ...picker, options };
        const { onChange } = controlled('draft', (props) => <RadioField component={component} {...props} />);
        expect(screen.getByRole('radio', { name: 'Draft' }).getAttribute('aria-checked')).toBe('true');
        fireEvent.click(screen.getByRole('radio', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        expect(screen.getByRole('radio', { name: 'Published' }).getAttribute('aria-checked')).toBe('true');
    });

    it("writes a boolean from a boolean radio, labelled from the locale's catalog", () => {
        const component = { ...base, boolean: true };
        const { onChange } = controlled(true, (props) => <RadioField component={component} {...props} />);
        expect(screen.getByRole('radio', { name: 'Yes' }).getAttribute('aria-checked')).toBe('true');
        fireEvent.click(screen.getByRole('radio', { name: 'No' }));
        expect(onChange).toHaveBeenLastCalledWith(false);
        fireEvent.click(screen.getByRole('radio', { name: 'Yes' }));
        expect(onChange).toHaveBeenLastCalledWith(true);
    });

    it('describes an option under its label', () => {
        const component = { ...base, options, descriptions: { published: 'Readers can see it.' } };
        controlled('draft', (props) => <RadioField component={component} {...props} />);
        const published = screen.getByRole('radio', { name: 'Published' });
        const description = document.getElementById(published.getAttribute('aria-describedby') ?? '');
        expect(description?.textContent).toBe('Readers can see it.');
        expect(screen.getByRole('radio', { name: 'Draft' }).getAttribute('aria-describedby')).toBeNull();
    });

    it('lays its options out in its columns, down each one, and keeps a disabled option from being checked', () => {
        const component = { ...base, options, columns: { default: 2 }, gridDirection: 'column' as const };
        const { onChange } = controlled('draft', (props) => (
            <RadioField component={{ ...component, disabledOptions: ['published'] }} {...props} />
        ));
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(published);
        expect(onChange).not.toHaveBeenCalled();
        expect(document.querySelector('[data-slot="grid"]')?.className).toContain('columns-(--choice-columns)');
    });

    it("dims a disabled option's label with its radio, and marks a required legend as a label is marked", () => {
        const component = { ...base, options, required: true, disabledOptions: ['published'] };
        controlled('draft', (props) => <RadioField component={component} {...props} />);
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.closest('[data-slot="field"]')?.getAttribute('data-disabled')).toBe('true');
        expect(
            screen.getByRole('radio', { name: 'Draft' }).closest('[data-slot="field"]')?.hasAttribute('data-disabled'),
        ).toBe(false);
        const legend = document.querySelector('[data-slot="field-legend"]')!;
        expect(legend.querySelector('[aria-hidden="true"]')?.className).toContain('text-danger-text');
        // As far over its options as a label is over its control.
        expect(legend.className.split(' ')).toContain('mb-2');
        expect(legend.className.split(' ')).not.toContain('mb-1.5');
    });
});

describe('SelectField', () => {
    const url = '/admin/posts';

    it('shows the chosen option and writes another', async () => {
        const component = { ...base, options };
        const { onChange } = controlled('draft', (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const trigger = screen.getByRole('combobox');
        expect(trigger.textContent).toContain('Draft');
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        expect(trigger.textContent).toContain('Published');
    });

    it('clears the choice of a nullable column with the button beside it', () => {
        const component = { ...base, options, nullable: true };
        const { onChange } = controlled('draft', (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Clear' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
    });

    it("draws a plain and a searchable select's clear at one size, and every select's text at the inputs' size on a phone", () => {
        const look = (component: Select) => {
            controlled('draft', (props) => <SelectField component={component} optionsUrl={url} {...props} />);
            const icon = screen.getByRole('button', { name: 'Clear' }).querySelector('svg')!.getAttribute('class');
            const trigger = screen.getByRole('combobox').className.split(' ');
            cleanup();
            return { icon: icon!.split(' ').filter((name) => name.startsWith('size-')), trigger };
        };
        const plain = look({ ...base, options, nullable: true } as Select);
        const searchable = look({ ...base, options, nullable: true, searchable: true } as Select);
        expect([plain.icon, searchable.icon]).toEqual([['size-4'], ['size-4']]);
        expect(plain.trigger).toContain('max-md:text-base');
        expect(searchable.trigger).toContain('text-base');
        controlled(['draft'], (props) => (
            <SelectField component={{ ...base, options, multiple: true } as Select} optionsUrl={url} {...props} />
        ));
        expect(screen.getByRole('combobox').className.split(' ')).toContain('max-md:text-base');
    });

    it('writes a list from a multiple select', async () => {
        const component = { ...base, options, multiple: true };
        const { onChange } = controlled(['draft'], (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('combobox'));
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
    });

    it('writes the option chosen from a search', async () => {
        const component = { ...base, options, searchable: true };
        const { onChange } = controlled(null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const input = screen.getByRole('combobox');
        fireEvent.input(input, { target: { value: 'Pub' } });
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        expect(screen.queryByRole('option', { name: 'Draft' })).toBeNull();
        fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
    });

    it('writes the list chosen from a search', async () => {
        const component = { ...base, options, searchable: true, multiple: true };
        const { onChange } = controlled(['published'], (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        fireEvent.click(await screen.findByRole('option', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['published', 'draft']);
    });

    it("writes the related records chosen from the server's search, starting with their preloaded labels", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = { ...base, name: 'tags', multiple: true, relationship: { titleAttribute: 'name' } };
        const { onChange } = controlled(['7'], (props) => (
            <SelectField
                component={component}
                optionsUrl={url}
                optionLabel={[{ value: '7', label: 'Rust' }]}
                {...props}
            />
        ));
        expect(screen.getByText('Rust')).toBeTruthy();
        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
        fireEvent.click(await screen.findByRole('option', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['7', 'draft']);
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: `${url}/fields/tags/options` }));
        vi.restoreAllMocks();
    });

    it('shows option groups under their headings and keeps disabled options from being chosen', async () => {
        const component = {
            ...base,
            options: [{ value: 'any', label: 'Anywhere' }],
            optionGroups: [{ label: 'France', options: [{ value: 'paris', label: 'Paris' }] }],
            disabledOptions: ['any'],
        };
        const { onChange } = controlled(null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        fireEvent.click(screen.getByRole('combobox'));
        expect(await screen.findByText('France')).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Anywhere' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(screen.getByRole('option', { name: 'Paris' }));
        expect(onChange).toHaveBeenLastCalledWith('paris');
    });

    it('offers no more options once a multiple select holds its most', async () => {
        const component = { ...base, options, multiple: true, maxItems: 1 };
        controlled(['draft'], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.click(screen.getByRole('combobox'));
        const published = await screen.findByRole('option', { name: 'Published' });
        expect(published.getAttribute('aria-disabled')).toBe('true');
        expect(screen.getByRole('option', { name: 'Draft' }).getAttribute('aria-disabled')).toBeNull();
    });

    it('writes booleans from a boolean select', async () => {
        const component = { ...base, boolean: true };
        const { onChange } = controlled(true, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        const trigger = screen.getByRole('combobox');
        expect(trigger.textContent).toContain('Yes');
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'No' }));
        expect(onChange).toHaveBeenLastCalledWith(false);
    });

    it('preloads the related records, leaving out the record being edited', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = {
            ...base,
            name: 'parent_id',
            relationship: { titleAttribute: 'name', preload: true, ignoreRecord: true },
        };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} recordKey="4" {...props} />);
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: `${url}/fields/parent_id/options`, params: { record: '4', page: 1 } }),
            ),
        );
        vi.restoreAllMocks();
    });
});

describe('SelectField with options from another field', () => {
    const url = '/admin/posts';
    const cities: Record<string, SelectOption[]> = {
        '1': [
            { value: '10', label: 'Paris' },
            { value: '11', label: 'Lyon' },
        ],
        '2': [{ value: '20', label: 'Berlin' }],
    };
    const component = { ...base, name: 'city_id', nullable: true, optionsFrom: 'country_id' };

    afterEach(() => vi.restoreAllMocks());

    /** Renders the city select under a country of `initial`, which `setParent` changes, over the endpoint's cities. */
    function dependent(initial: FormDataConvertible) {
        const request = vi.fn(async ({ params }: { params: { parent: string } }) => ({
            data: JSON.stringify(cities[params.parent] ?? []),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parent: FormDataConvertible) => void = () => {};
        function City(props: Contract) {
            const [parent, setParent] = useState(initial);
            set = setParent;
            return <SelectField component={component} optionsUrl={url} parentValue={parent} {...props} />;
        }
        const { onChange } = controlled('10', (props) => <City {...props} />);
        const parents = () => request.mock.calls.map(([config]) => config.params.parent);
        return { onChange, parents, setParent: (parent: FormDataConvertible) => act(() => set(parent)) };
    }

    it("loads the parent's options and drops a choice that a new parent doesn't offer", async () => {
        const { onChange, parents, setParent } = dependent(1);
        const trigger = screen.getByRole('combobox');
        await waitFor(() => expect(trigger.textContent).toContain('Paris'));
        expect(parents()).toEqual(['1']);

        setParent(2);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual(['1', '2']);
        fireEvent.click(trigger);
        fireEvent.click(await screen.findByRole('option', { name: 'Berlin' }));
        expect(onChange).toHaveBeenLastCalledWith('20');

        setParent(null);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual(['1', '2']);
    });

    it('waits for the parent to settle, and keeps a choice that its options include', async () => {
        const { onChange, parents, setParent } = dependent(1);
        await waitFor(() => expect(parents()).toEqual(['1']));
        setParent(2);
        setParent(1);
        await waitFor(() => expect(parents()).toEqual(['1', '1']));
        await waitFor(() => expect(screen.getByRole('combobox').textContent).toContain('Paris'));
        expect(onChange).not.toHaveBeenCalled();
    });

    it('loads the options of several parents for all their values, and none while one has no value', async () => {
        const rooms = { ...base, name: 'room', nullable: true, optionsFrom: ['city_id', 'floor'] };
        const request = vi.fn(async ({ params }: { params: { parent: string[] } }) => ({
            data: JSON.stringify([{ value: params.parent.join('-'), label: `Room ${params.parent[1]}` }]),
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        let set: (parents: FormDataConvertible[]) => void = () => {};
        function Room(props: Contract) {
            const [parents, setParents] = useState<FormDataConvertible[]>([10, 2]);
            set = setParents;
            return <SelectField component={rooms} optionsUrl={url} parentValue={parents} {...props} />;
        }
        const { onChange } = controlled('10-2', (props) => <Room {...props} />);
        const parents = () => request.mock.calls.map(([config]) => config.params.parent);
        await waitFor(() => expect(screen.getByRole('combobox').textContent).toContain('Room 2'));
        expect(parents()).toEqual([['10', '2']]);

        act(() => set([10, null]));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(null));
        expect(parents()).toEqual([['10', '2']]);

        act(() => set([10, 3]));
        await waitFor(() =>
            expect(parents()).toEqual([
                ['10', '2'],
                ['10', '3'],
            ]),
        );
    });
});

describe("the selects and the tags input as WAI-ARIA's combobox", () => {
    const url = '/admin/posts';

    afterEach(() => vi.restoreAllMocks());

    /**
     * Runs UI SDK's check of the combobox pattern on a field: its role, name, expanded state and popup, the references
     * between them, and its keys. The select's popup follows the select-only combobox, and a search's the editable one.
     */
    async function checkCombobox() {
        await act(async () => {
            await checkPattern(screen.getByRole('combobox').closest('[data-slot="field"]')!, 'combobox');
        });
    }

    it.each<[string, Partial<Select>]>([
        ['a select', { options }],
        ['a multiple select', { options, multiple: true }],
        ['a searchable select', { options, searchable: true }],
        ['a searchable multiple select', { options, searchable: true, multiple: true }],
        [
            'a select with option groups',
            { options, optionGroups: [{ label: 'Archive', options: [{ value: 'archived', label: 'Archived' }] }] },
        ],
    ])('builds %s', async (_, select) => {
        const component = { ...base, label: 'Status', ...select };
        controlled(component.multiple ? [] : null, (props) => (
            <SelectField component={component} optionsUrl={url} {...props} />
        ));
        await checkCombobox();
    });

    it("builds a relationship select on the server's search", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = {
            ...base,
            name: 'tags',
            label: 'Tags',
            multiple: true,
            relationship: { titleAttribute: 'name' },
        };
        controlled([], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        await checkCombobox();
    });

    it('builds the tags input with suggestions', async () => {
        controlled([], (props) => (
            <TagsInputField component={{ ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }} {...props} />
        ));
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => <TagsInputField component={{ ...base, label: 'Tags' }} {...props} />);
        await checkCombobox();
    });
});

// T35.9: each combobox announces its results and its removed chips in the panel's language, not UI SDK's English.
describe("the selects' and the tags input's announcements", () => {
    const url = '/admin/posts';

    afterEach(() => {
        vi.restoreAllMocks();
        vi.mocked(usePage).mockRestore();
    });

    /** Gives the page Vietnamese words for a list's announcements, over the English catalog. */
    function vietnamese() {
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

    /** What UI SDK's shared live regions say now. */
    const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');

    it('says how many options a searchable select finds', async () => {
        vietnamese();
        const component = { ...base, label: 'Status', options, searchable: true };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'dra' } });
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'zz' } });
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it('names the chip that a multiple select removes', async () => {
        vietnamese();
        const component = { ...base, label: 'Status', options, searchable: true, multiple: true };
        controlled(['draft'], (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Remove Draft' }));
        await waitFor(() => expect(announced()).toContain('Đã bỏ Draft'));
    });

    it("says what a relationship select's search on the server found", async () => {
        vietnamese();
        const request = vi.fn(async () => ({ data: JSON.stringify([]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const component = { ...base, name: 'venue_id', label: 'Venue', relationship: { titleAttribute: 'name' } };
        controlled(null, (props) => <SelectField component={component} optionsUrl={url} {...props} />);
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Ha' } });
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({
                    params: expect.objectContaining({ search: 'Ha' }),
                }),
            ),
        );
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it('names the tag that the tags input removes', async () => {
        vietnamese();
        controlled(['rust'], (props) => <TagsInputField component={{ ...base, label: 'Tags' }} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        await waitFor(() => expect(announced()).toContain('Đã bỏ rust'));
    });
});

describe('ToggleButtonsField', () => {
    it("presses the chosen option's button and writes another, keeping a choice on a required column", () => {
        const component = { ...base, options, colors: { published: 'success' as const } };
        const { onChange } = controlled('draft', (props) => <ToggleButtonsField component={component} {...props} />);
        const draft = screen.getByRole('button', { name: 'Draft' });
        expect(draft.getAttribute('aria-pressed')).toBe('true');
        fireEvent.click(screen.getByRole('button', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        const published = screen.getByRole('button', { name: 'Published' });
        expect(published.className).toContain('data-pressed:bg-success');
        expect(published.classList).toContain('data-pressed:selected-segment');
        fireEvent.click(published);
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('writes null when a nullable choice is pressed again, and booleans from a boolean field', () => {
        const nullable = { ...base, options, nullable: true };
        const first = controlled('draft', (props) => <ToggleButtonsField component={nullable} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Draft' }));
        expect(first.onChange).toHaveBeenLastCalledWith(null);
        cleanup();
        const boolean = { ...base, boolean: true };
        const second = controlled(true, (props) => <ToggleButtonsField component={boolean} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'No' }));
        expect(second.onChange).toHaveBeenLastCalledWith(false);
    });

    it('writes the list of the chosen options when it chooses several', () => {
        const component = { ...base, options, multiple: true };
        const { onChange } = controlled(['draft'], (props) => <ToggleButtonsField component={component} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        fireEvent.click(screen.getByRole('button', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['published']);
    });

    it('shows its icons alone with tooltips, names each button for a screen reader, and skips a disabled one', async () => {
        const component = {
            ...base,
            options,
            icons: { draft: 'pencil' as const, published: 'globe' as const },
            tooltips: { draft: 'Only the staff see it', published: 'Readers see it' },
            hiddenButtonLabels: true,
            disabledOptions: ['published'],
            size: 'lg' as const,
            fullWidth: true,
        };
        const { onChange } = controlled('draft', (props) => <ToggleButtonsField component={component} {...props} />);
        const published = screen.getByRole('button', { name: 'Published' });
        expect(screen.getByText('Published').className).toContain('sr-only');
        expect(published.hasAttribute('disabled') || published.getAttribute('aria-disabled') === 'true').toBe(true);
        fireEvent.click(published);
        expect(onChange).not.toHaveBeenCalled();
        expect(published.className).toContain('flex-1');
        fireEvent.focus(screen.getByRole('button', { name: 'Draft' }));
        expect(await screen.findByText('Only the staff see it')).toBeTruthy();
    });

    it('fills its columns top to bottom with buttons as wide as a column, in the column direction', () => {
        const component = { ...base, options, columns: { default: 2 }, gridDirection: 'column' as const };
        controlled('draft', (props) => <ToggleButtonsField component={component} {...props} />);
        const draft = screen.getByRole('button', { name: 'Draft' });
        expect(draft.parentElement!.className).toContain('columns-');
        expect(draft.className).toMatch(/(^|\s)flex(\s|$)/);
        expect(draft.className).not.toContain('inline-flex');
        expect(draft.className).toContain('w-full');
    });

    it('keeps separate edges when grouped choices have explicit columns', () => {
        const component = { ...base, options, grouped: true, columns: { default: 2 } };
        controlled('draft', (props) => <ToggleButtonsField component={component} {...props} />);
        const group = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(group.classList).toContain('grid');
        expect(group.getAttribute('data-spacing')).toBe('2');
    });

    it("keeps the registry's gap between separate buttons, which only wrap when they aren't joined", () => {
        controlled('draft', (props) => <ToggleButtonsField component={{ ...base, options }} {...props} />);
        const separate = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(separate.style.getPropertyValue('--gap')).toBe('2');
        expect(separate.className).toContain('flex-wrap');
        cleanup();
        controlled('draft', (props) => (
            <ToggleButtonsField component={{ ...base, options, grouped: true }} {...props} />
        ));
        const joined = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(joined.getAttribute('data-spacing')).toBe('0');
        expect(joined.className).not.toContain('flex-wrap');
    });

    it('joins grouped buttons in one row while it fits, parts them to wrap once it does not, and joins them again', () => {
        const observers = new Set<() => void>();
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(private report: () => void) {}
                observe() {
                    observers.add(this.report);
                }
                disconnect() {
                    observers.delete(this.report);
                }
            },
        );
        const widths = { row: 400, field: 300 };
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(function (this: HTMLElement) {
            return this.tagName === 'DIV' && !!this.querySelector(':scope > [aria-pressed]') ? widths.row : 0;
        });
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(function (this: HTMLElement) {
            return this.dataset.slot === 'field-set' ? widths.field : 0;
        });
        controlled('draft', (props) => (
            <ToggleButtonsField component={{ ...base, options, grouped: true }} {...props} />
        ));
        const draft = screen.getByRole('button', { name: 'Draft' });
        const group = draft.parentElement!;
        // Never a column: the buttons stay in rows, and the arrows move along them.
        expect(group.getAttribute('data-orientation')).toBe('horizontal');
        expect(group.getAttribute('data-spacing')).toBe('2');
        expect(group.className).toContain('flex-wrap');
        // A narrower font can make the joined row fit below its original width.
        widths.row = 340;
        widths.field = 350;
        act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-spacing')).toBe('0');
        widths.field = 300;
        act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-spacing')).toBe('2');
        widths.field = 500;
        act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-orientation')).toBe('horizontal');
        expect(group.getAttribute('data-spacing')).toBe('0');
        expect(group.className).not.toContain('flex-wrap');
        act(() => draft.focus());
        fireEvent.keyDown(draft, { key: 'ArrowRight' });
        expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Published' }));
        vi.unstubAllGlobals();
        vi.restoreAllMocks();
    });
});

describe('TagsInputField', () => {
    it('sets an uncoloured chip on the secondary tone, above the card that the field shows, and a coloured one on its tint', () => {
        const chip = (component: FieldBase) => {
            controlled(['rust'], (props) => <TagsInputField component={component} {...props} />);
            const classes = document.querySelector('[data-slot="combobox-chip"]')!.className.split(' ');
            cleanup();
            return classes;
        };
        expect(chip(base)).toContain('bg-secondary');
        expect(chip(base)).not.toContain('bg-muted');
        expect(chip({ ...base, color: 'primary' } as FieldBase)).toContain('bg-primary-subtle');
        controlled(['draft'], (props) => (
            <SelectField
                component={{ ...base, options, multiple: true, searchable: true }}
                optionsUrl="/admin"
                {...props}
            />
        ));
        expect(document.querySelector('[data-slot="combobox-chip"]')!.className.split(' ')).toContain('bg-secondary');
    });

    it('leaves Tab to the browser on a read-only field without offering to add tags', () => {
        const { onChange } = controlled(['rust'], (props) => (
            <TagsInputField component={{ ...base, readOnly: true, splitKeys: ['Tab'] }} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input.hasAttribute('placeholder')).toBe(false);
        expect(fireEvent.keyDown(input, { key: 'Tab' })).toBe(true);
        expect(onChange).not.toHaveBeenCalled();
    });

    it('moves a tag by the keys on the handle in its chip, and by its buttons with reorderableWithButtons', async () => {
        const component = { ...base, reorderable: true };
        const { onChange } = controlled(['rust', 'laravel', 'inertia'], (props) => (
            <TagsInputField component={component} {...props} />
        ));
        expect(screen.queryByRole('button', { name: 'Move laravel back' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder inertia' });
        fireEvent.keyDown(handle, { key: ' ' });
        fireEvent.keyDown(handle, { key: 'Home' });
        fireEvent.keyDown(handle, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['inertia', 'rust', 'laravel']);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped inertia at position 1 of 3.'));
        cleanup();
        const buttons = controlled(['rust', 'laravel'], (props) => (
            <TagsInputField component={{ ...component, reorderableWithButtons: true }} {...props} />
        ));
        const back = screen.getByRole('button', { name: 'Move rust back' });
        expect(back.hasAttribute('disabled')).toBe(true);
        // The chip at the start keeps its look and its other buttons, though it can't move back.
        const chip = back.parentElement!;
        expect(chip.className).toContain('has-disabled:opacity-100');
        expect(chip.className).not.toContain('has-disabled:opacity-50');
        fireEvent.click(screen.getByRole('button', { name: 'Move rust forward' }));
        expect(buttons.onChange).toHaveBeenLastCalledWith(['laravel', 'rust']);
    });

    it('adds a tag on Enter, removes one by its button or Backspace, and skips repeats', () => {
        const { onChange } = controlled(['rust'], (props) => <TagsInputField component={base} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: ' laravel ' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'laravel']);
        expect(input).toHaveProperty('value', '');
        fireEvent.change(input, { target: { value: 'rust' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
        fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        expect(onChange).toHaveBeenLastCalledWith(['laravel']);
        fireEvent.keyDown(input, { key: 'Backspace' });
        expect(onChange).toHaveBeenLastCalledWith([]);
    });

    it("adds the tags typed or pasted before a text column's separator, and the rest on Tab", () => {
        const component = { ...base, separator: ',' };
        const { onChange } = controlled([], (props) => <TagsInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'a, b,c' } });
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b']);
        expect(input).toHaveProperty('value', 'c');
        fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b', 'c']);
        expect(input).toHaveProperty('value', '');
    });

    it.each<[string, (input: HTMLElement, save: HTMLElement) => void]>([
        [
            'Tab',
            (input, save) => {
                fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
                act(() => save.focus());
            },
        ],
        [
            'a click on Save',
            (_, save) => {
                fireEvent.pointerDown(save);
                fireEvent.mouseDown(save);
                act(() => save.focus());
                fireEvent.click(save);
            },
        ],
    ])('keeps the text typed as a tag on %s, and drops it on Escape', (_, leave) => {
        const { onChange } = controlled(['rust'], (props) => (
            <>
                <TagsInputField component={{ ...base, suggestions: ['rust', 'laravel'] }} {...props} />
                <button type="button">Save</button>
            </>
        ));
        const input = screen.getByLabelText('Title');
        const save = screen.getByRole('button', { name: 'Save' });
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'axum' } });
        leave(input, save);
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        expect(input).toHaveProperty('value', '');
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'tokio' } });
        fireEvent.keyDown(input, { key: 'Escape', code: 'Escape' });
        leave(input, save);
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('adds a tag on each of its split keys, shows it between its prefix and suffix, and stops at its most', () => {
        const component = { ...base, splitKeys: [' ' as const], tagPrefix: '#', maxItems: 2, color: 'info' as const };
        const { onChange } = controlled(['rust'], (props) => <TagsInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: 'axum' } });
        fireEvent.keyDown(input, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        const chip = screen.getByText('#axum', { exact: false });
        expect(chip.closest('[data-slot="combobox-chip"]')?.className).toContain('bg-info-subtle');
        fireEvent.change(input, { target: { value: 'tokio' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
    });
});

describe('KeyValueField', () => {
    it('edits a row per key, adds and deletes rows, and leaves out a row without a key', () => {
        const { onChange, set } = controlled({ venue: 'Hall A' }, (props) => (
            <KeyValueField component={base} {...props} />
        ));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('value', 'venue');
        fireEvent.change(screen.getByLabelText('Value 1'), { target: { value: 'Hall B' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
        fireEvent.click(screen.getByRole('button', { name: 'Add row' }));
        expect(onChange).toHaveBeenCalledTimes(1);
        fireEvent.change(screen.getByLabelText('Value 2'), { target: { value: '2' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
        expect(screen.getByLabelText('Value 2')).toHaveProperty('value', '2');
        fireEvent.change(screen.getByLabelText('Key 2'), { target: { value: 'floor' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B', floor: '2' });
        fireEvent.click(screen.getByRole('button', { name: 'Delete row 1' }));
        expect(onChange).toHaveBeenLastCalledWith({ floor: '2' });
        set({});
        expect(screen.queryByLabelText('Key 1')).toBeNull();
    });

    it("keeps a row's inputs and their focus as a row before it goes (U14)", () => {
        controlled({ venue: 'Hall A', floor: '2' }, (props) => <KeyValueField component={base} {...props} />);
        const floor = screen.getByLabelText<HTMLInputElement>('Value 2');
        floor.focus();
        fireEvent.click(screen.getByRole('button', { name: 'Delete row 1' }));
        expect(screen.getByLabelText('Value 1')).toBe(floor);
        expect(floor.value).toBe('2');
        expect(document.activeElement).toBe(floor);
    });

    it('keeps its stored keys and offers no add or delete button when it is locked', () => {
        const component = { ...base, addable: false, deletable: false, editableKeys: false };
        const { onChange } = controlled({ venue: 'Hall A' }, (props) => (
            <KeyValueField component={component} {...props} />
        ));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('readOnly', true);
        expect(screen.queryByRole('button', { name: 'Add row' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Delete row 1' })).toBeNull();
        fireEvent.change(screen.getByLabelText('Value 1'), { target: { value: 'Hall B' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
    });
});

describe('ColorPickerField', () => {
    it('writes the typed color, and null when a nullable column is cleared by its button', () => {
        const component = { ...base, nullable: true };
        const { onChange } = controlled('#FFF', (props) => <ColorPickerField component={component} {...props} />);
        const input = screen.getByRole('textbox', { name: 'Title' });
        fireEvent.change(input, { target: { value: '#f59e0b' } });
        expect(onChange).toHaveBeenLastCalledWith('#f59e0b');
        fireEvent.click(screen.getByRole('button', { name: 'Clear the color' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(input).toHaveProperty('value', '');
        expect(screen.queryByRole('button', { name: 'Clear the color' })).toBeNull();
    });

    it('draws its area and sliders from the gradients that UI SDK sets, the transparency over a checkerboard', async () => {
        controlled('#2563eb', (props) => <ColorPickerField component={{ ...base, alpha: true }} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Pick a color' }));
        const classes = async (part: string) => {
            await waitFor(() => expect(document.querySelector(part)).not.toBeNull());
            return [...document.querySelectorAll(part)].map((element) => element.className.split(' '));
        };
        // `bg-(--x)` would set the background's colour, which a gradient isn't.
        expect(await classes('[data-slot="color-picker-area"]')).toEqual([
            expect.arrayContaining(['bg-(image:--color-area-background)']),
        ]);
        const [hue, transparency] = await classes('[data-slot="color-picker-slider"]');
        expect(hue).toContain('bg-(image:--color-slider-background)');
        expect(transparency).toContain('alpha-track');
    });

    it('opens its picker against the whole field rather than the swatch inside it', async () => {
        controlled('#2563eb', (props) => <ColorPickerField component={base} {...props} />);
        const rect = (left: number, top: number, width: number, height: number) => () =>
            DOMRect.fromRect({ x: left, y: top, width, height });
        document.querySelector<HTMLElement>('[data-slot="input-group"]')!.getBoundingClientRect = rect(
            100,
            50,
            300,
            32,
        );
        const trigger = screen.getByRole('button', { name: 'Pick a color' });
        trigger.getBoundingClientRect = rect(108, 54, 24, 24);
        fireEvent.click(trigger);
        const popup = await screen.findByRole('dialog');
        await waitFor(() => expect(popup.style.getPropertyValue('--anchor-width')).toBe('300px'));
    });

    it("picks one of its swatches in the field's format", async () => {
        const component = { ...base, format: 'rgb' as const, swatches: ['#2563eb', '#16a34a'] };
        const { onChange } = controlled('', (props) => <ColorPickerField component={component} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Pick a color' }));
        const swatches = await screen.findByRole('listbox', { name: 'Suggested colors' });
        fireEvent.click(swatches.querySelectorAll('[role="option"]')[1]);
        expect(onChange).toHaveBeenLastCalledWith('rgb(22 163 74)');
    });
});

describe('TimePickerField', () => {
    it('shows the time, without seconds when it asks, and writes it or null when empty', () => {
        const component = { ...native, withoutSeconds: true };
        const { onChange } = controlled('18:30:00', (props) => <TimePickerField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '18:30');
        expect(input.getAttribute('step')).toBe('60');
        fireEvent.change(input, { target: { value: '09:15' } });
        expect(onChange).toHaveBeenLastCalledWith('09:15');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('sizes each segment of the designed input to its text, which an input otherwise takes from its size', () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' });
        expect(time.className).toContain(
            '[&_[data-slot=time-input-segment]:not([data-type=literal])]:field-sizing-content',
        );
    });

    // A segmented box stacked under a stepped select of the same form ended 5 px short of it.
    it("starts the designed input at a stepped time's width, which its segments may grow past", () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' }).classList;
        expect([...time]).toEqual(expect.arrayContaining(['min-w-field-time', 'w-fit']));
        expect(time).not.toContain('min-w-0');
    });

    it('steps each part of the designed input with the arrow keys', () => {
        const component = { ...base, withoutSeconds: true };
        const { onChange } = controlled('18:30:00', (props) => <TimePickerField component={component} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' });
        expect(time.id).toBe('title');
        fireEvent.keyDown(screen.getByRole('spinbutton', { name: /minute/i }), { key: 'ArrowUp' });
        expect(onChange).toHaveBeenLastCalledWith('18:31');
    });

    // P72: the registry's merge keeps its fit beside a width it doesn't know, which sorts before it, and a field gives
    // its children its full width, so the time's width took neither until it was important.
    it("takes the time's width as an important utility, over the registry's fit and its field's full width", () => {
        controlled(null, (props) => <TimePickerField component={{ ...base, minutesStep: 30 }} {...props} />);
        const trigger = screen.getByLabelText('Title');
        expect([...trigger.classList]).toEqual(expect.arrayContaining(['w-field-time!', 'max-w-full']));
        expect([...trigger.classList]).not.toContain('w-field-time');
    });

    it('lists the times its steps allow within its bounds', async () => {
        const component = { ...base, minutesStep: 30, minTime: '09:00:00', maxTime: '11:00:00' };
        const { onChange } = controlled(null, (props) => <TimePickerField component={component} {...props} />);
        fireEvent.click(screen.getByLabelText('Title'));
        const times = await screen.findAllByRole('option');
        expect(times.map((option) => option.textContent?.replace(/\s/g, ' '))).toEqual([
            '09:00 AM',
            '09:30 AM',
            '10:00 AM',
            '10:30 AM',
            '11:00 AM',
        ]);
        fireEvent.click(times[1]);
        expect(onChange).toHaveBeenLastCalledWith('09:30:00');
    });
});

describe('DateRangePickerField', () => {
    const range = { label: 'When', children: [] };
    const starts = {
        ...picker,
        name: 'starts_at',
        label: 'Starts at',
        timezone: 'UTC',
        minutesStep: 15,
        defaultFocusedDate: '2027-03-01',
    };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at', defaultFocusedDate: undefined };

    /** Renders a range over a value for each end in React state, and records what each end writes. */
    function rangeOf(start: string | null, end: string | null, component = range) {
        const writes = { start: vi.fn(), end: vi.fn() };
        function Store() {
            const [from, setFrom] = useState<FormDataConvertible>(start);
            const [to, setTo] = useState<FormDataConvertible>(end);
            const props = (
                value: FormDataConvertible,
                set: (value: FormDataConvertible) => void,
                write: (value: FormDataConvertible) => void,
                name: string,
            ) => ({
                value,
                onChange: (next: FormDataConvertible) => {
                    write(next);
                    set(next);
                },
                id: name,
                disabled: false,
            });
            return (
                <DateRangePickerField
                    component={component}
                    start={{ component: starts, ...props(from, setFrom, writes.start, 'starts_at') }}
                    end={{ component: ends, ...props(to, setTo, writes.end, 'ends_at') }}
                />
            );
        }
        render(<Store />);
        return writes;
    }

    it('labels the range and an input for each end, and picks both ends in one calendar', async () => {
        const writes = rangeOf(null, null, { ...range, helperText: 'Venues book by the quarter hour.' } as never);
        expect(screen.getByRole('group', { name: 'When' })).toBeTruthy();
        expect(screen.getByLabelText('Starts at').getAttribute('aria-describedby')).toContain('starts_at-range');
        expect(screen.getByLabelText('Ends at')).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for When' }));
        await screen.findByRole('grid', { name: 'March 2027' });
        fireEvent.click(screen.getByRole('gridcell', { name: /March 2, 2027/ }));
        fireEvent.click(screen.getByRole('gridcell', { name: /March 4, 2027/ }));
        const [start] = writes.start.mock.lastCall!;
        const [end] = writes.end.mock.lastCall!;
        expect(start).toBe('2027-03-02T00:00:00.000Z');
        expect(end).toBe('2027-03-04T00:00:00.000Z');
    });

    it("opens the calendar from either end, whose input is the schema's width at most (B14)", async () => {
        rangeOf(null, null);
        for (const label of ['Starts at', 'Ends at']) {
            const box = screen.getByLabelText(label).parentElement!;
            expect(box.className).toContain('max-w-(--input-width)');
            expect(box.style.getPropertyValue('--input-width')).toBe('10rem');
            expect(box.className).not.toMatch(/(^|\s)sm:w-/);
        }
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Ends at' }));
        expect(await screen.findByRole('grid', { name: 'March 2027' })).toBeTruthy();
    });

    it("writes each end's time from its own list of steps", async () => {
        const writes = rangeOf('2027-03-04T11:00:00Z', '2027-03-04T14:00:00Z');
        expect(screen.getByLabelText('Starts at')).toHaveProperty('value', expect.stringMatching(/2027|3\/4/));
        fireEvent.click(screen.getByRole('combobox', { name: 'Time of Ends at' }));
        fireEvent.click(await screen.findByRole('option', { name: /^03:45\sPM$/ }));
        expect(writes.end).toHaveBeenLastCalledWith('2027-03-04T15:45:00.000Z');
        expect(writes.start).not.toHaveBeenCalled();
    });

    // P72: the ends kept the registry's page grey beside a row of fields on the card.
    it("draws each end's date as a field draws its control: on the card, dashed when read-only, muted when disabled", () => {
        const look = (readOnly: boolean, disabled: boolean) => {
            const props = (component: typeof starts | typeof ends, id: string) => ({
                component: { ...component, readOnly },
                value: null,
                onChange: () => {},
                id,
                disabled,
            });
            render(
                <DateRangePickerField
                    component={range}
                    start={props(starts, 'starts_at')}
                    end={props(ends, 'ends_at')}
                />,
            );
            const classes = ['Starts at', 'Ends at'].map((label) => screen.getByLabelText(label).className.split(' '));
            cleanup();
            return classes;
        };
        for (const end of look(false, false)) {
            expect(end).toEqual(expect.arrayContaining(['bg-card', 'dark:bg-transparent', 'text-foreground']));
            expect(end).not.toContain('bg-transparent');
        }
        for (const end of look(true, false))
            expect(end).toEqual(expect.arrayContaining(['border-dashed', 'bg-transparent!']));
        for (const end of look(false, true)) {
            expect(end).toEqual(expect.arrayContaining(['bg-transparent!', 'text-muted-foreground', 'opacity-100!']));
        }
    });

    it('clears both ends when either date is cleared', () => {
        const writes = rangeOf('2027-03-04T11:00:00Z', '2027-03-04T14:00:00Z');
        const end = screen.getByLabelText('Ends at');
        fireEvent.change(end, { target: { value: '' } });
        fireEvent.keyDown(end, { key: 'Enter' });
        expect(writes.start).toHaveBeenLastCalledWith(null);
        expect(writes.end).toHaveBeenLastCalledWith(null);
    });
});

describe('SliderField', () => {
    const slider = { ...base, label: 'Rating', minValue: 0, maxValue: 10, step: 2 };

    it('shows the value and writes the next step', () => {
        const { onChange } = controlled(4, (props) => <SliderField component={slider} {...props} />);
        const thumb = screen.getByRole('slider', { name: 'Rating' });
        expect(thumb).toHaveProperty('value', '4');
        expect(screen.getByText('4')).toBeTruthy();
        fireEvent.keyDown(thumb, { key: 'ArrowRight' });
        expect(onChange).toHaveBeenLastCalledWith(6);
    });

    it("starts an empty value at the minimum and names each end of a range's thumbs", () => {
        const { onChange } = controlled(null, (props) => (
            <SliderField component={{ ...slider, range: true }} {...props} />
        ));
        const low = screen.getByRole('slider', { name: 'Low end of Rating' });
        const high = screen.getByRole('slider', { name: 'High end of Rating' });
        expect([low, high].map((thumb) => (thumb as HTMLInputElement).value)).toEqual(['0', '10']);
        fireEvent.keyDown(high, { key: 'ArrowLeft' });
        expect(onChange).toHaveBeenLastCalledWith([0, 8]);
    });
});

describe('CodeEditorField', () => {
    const editor = { ...base, label: 'Structured data', language: 'json' as const };

    it('shows the text, writes what is typed, and follows a value written elsewhere', () => {
        const { onChange, set } = controlled('{"a": 1}', (props) => <CodeEditorField component={editor} {...props} />);
        const content = screen.getByRole('textbox', { name: 'Structured data' });
        expect(content.id).toBe('title');
        expect(content.textContent).toBe('{"a": 1}');
        const view = EditorView.findFromDOM(content)!;
        act(() => view.dispatch({ changes: { from: view.state.doc.length, insert: '\n' } }));
        expect(onChange).toHaveBeenLastCalledWith('{"a": 1}\n');
        set('[]');
        expect(view.state.doc.toString()).toBe('[]');
    });

    it("writes null for a nullable column's empty editor, and edits nothing when read-only", () => {
        const { onChange } = controlled('x', (props) => (
            <CodeEditorField component={{ ...editor, nullable: true }} {...props} />
        ));
        const view = EditorView.findFromDOM(screen.getByRole('textbox', { name: 'Structured data' }))!;
        act(() => view.dispatch({ changes: { from: 0, to: 1 } }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        cleanup();
        controlled('x', (props) => <CodeEditorField component={{ ...editor, readOnly: true }} {...props} />);
        const content = screen.getByRole('textbox', { name: 'Structured data' });
        expect(content.getAttribute('contenteditable')).toBe('false');
        expect(content.getAttribute('aria-readonly')).toBe('true');
    });
});

describe('FileUploadField', () => {
    const cover = { ...base, name: 'cover', label: 'Cover', image: true, maxSize: 1 };
    const posts = { resource: 'posts', record: '7' };

    /** Answers each upload with the token of its file's name, once `release` lets it through. */
    function serve() {
        const waiting: (() => void)[] = [];
        const request = vi.fn(
            ({ data }: { data: FormData }) =>
                new Promise((resolve) => {
                    const file = data.get('file') as File;
                    waiting.push(() => resolve({ status: 200, data: `{"token":"t-${file.name}"}`, headers: {} }));
                }),
        );
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        return { request, release: () => act(async () => waiting.shift()?.()) };
    }

    function choose(...files: File[]) {
        fireEvent.change(document.querySelector('input[type=file]')!, { target: { files } });
    }

    const pdf = (name: string) => new File(['pdf'], name, { type: 'application/pdf' });

    it('uploads a chosen file for its target and writes its token, which the form waits for', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const end = vi.fn();
        const trackUpload = vi.fn(() => end);
        const { onChange } = controlled(null, (props) => (
            <FileUploadField component={cover} target={posts} trackUpload={trackUpload} {...props} />
        ));
        const file = new File(['png'], 'cover.png', { type: 'image/png' });
        expect(document.querySelector<HTMLInputElement>('input[type=file]')!.accept).toBe('image/*');
        choose(file);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('tok'));
        const sent = request.mock.calls[0][0] as { url: string; data: FormData };
        expect(sent.url.endsWith('/uploads')).toBe(true);
        expect(Object.fromEntries(sent.data.entries())).toEqual({
            resource: 'posts',
            record: '7',
            field: 'cover',
            file,
        });
        expect(trackUpload).toHaveBeenCalledTimes(1);
        expect(end).toHaveBeenCalledTimes(1);
        expect(screen.getByText('cover.png')).toBeTruthy();
        // One file fills the field: the next replaces it.
        expect(screen.queryByText('browse')).toBeNull();
        expect(screen.getByText('Replace').tagName).toBe('BUTTON');
        fireEvent.click(screen.getByRole('button', { name: 'Remove cover.png' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it("names a repeater item's field by its path, and an action's modal by the action", async () => {
        const { request, release } = serve();
        controlled([], (props) => (
            <FileUploadField
                component={{ ...base, name: 'slides', multiple: true }}
                target={{ resource: 'meetups', record: '3', action: 'upload-slides' }}
                path="sessions.slides"
                {...props}
            />
        ));
        choose(pdf('deck.pdf'));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        await release();
        const sent = request.mock.calls[0][0] as { data: FormData };
        expect([sent.data.get('action'), sent.data.get('field')]).toEqual(['upload-slides', 'sessions.slides']);
    });

    it('shows the stored file from its URL, and keeps a file outside its sizes from uploading', async () => {
        const request = vi.fn();
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const { set } = controlled('covers/a.png', (props) => (
            <FileUploadField
                component={{ ...cover, minSize: 1, maxSize: 2 }}
                target={posts}
                urls={{ 'covers/a.png': 'https://cdn.test/a.png' }}
                {...props}
            />
        ));
        expect(screen.getByText('a.png')).toBeTruthy();
        expect(document.querySelector('img')?.getAttribute('src')).toBe('https://cdn.test/a.png');
        set(null);
        choose(new File(['x'.repeat(4096)], 'large.png', { type: 'image/png' }));
        expect((await screen.findByRole('alert')).textContent).toBe('The file is larger than 2 KB.');
        fireEvent.click(screen.getByRole('button', { name: 'Remove large.png' }));
        choose(new File(['x'], 'small.png', { type: 'image/png' }));
        expect((await screen.findByRole('alert')).textContent).toBe('The file is smaller than 1 KB.');
        expect(request).not.toHaveBeenCalled();
    });

    it('reorders and removes the files of a list, and shows them without buttons when read-only', () => {
        const gallery = { ...base, name: 'gallery', multiple: true, reorderable: true };
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) => (
            <FileUploadField component={gallery} target={posts} {...props} />
        ));
        expect(screen.queryByRole('button', { name: 'Move b.pdf up' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder b.pdf' });
        fireEvent.keyDown(handle, { key: 'Enter' });
        fireEvent.keyDown(handle, { key: 'ArrowUp' });
        fireEvent.keyDown(handle, { key: 'Enter' });
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf', 'a.pdf']);
        fireEvent.click(screen.getByRole('button', { name: 'Remove a.pdf' }));
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf']);
        cleanup();
        controlled(['a.pdf'], (props) => (
            <FileUploadField component={{ ...gallery, readOnly: true }} target={posts} {...props} />
        ));
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryAllByRole('button')).toEqual([]);
    });

    it('moves a file with buttons too, with reorderableWithButtons', () => {
        const gallery = { ...base, name: 'gallery', multiple: true, reorderable: true, reorderableWithButtons: true };
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) => (
            <FileUploadField component={gallery} target={posts} {...props} />
        ));
        expect(screen.getByRole('button', { name: 'Reorder b.pdf' })).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Move b.pdf up' }));
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf', 'a.pdf']);
    });

    it('takes no file without a target, as a form that has nothing to upload for', () => {
        controlled(['a.pdf'], (props) => (
            <FileUploadField component={{ ...base, name: 'gallery', multiple: true }} {...props} />
        ));
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryByText('browse')).toBeNull();
    });

    it('adds new files at the start of a list, or at its end with appendFiles', async () => {
        const { release } = serve();
        const photos = { ...base, name: 'photos', multiple: true };
        const first = controlled(['a.pdf'], (props) => (
            <FileUploadField component={photos} target={posts} {...props} />
        ));
        choose(pdf('b.pdf'));
        await waitFor(() => expect(screen.getByRole('progressbar', { name: 'Uploading b.pdf' })).toBeTruthy());
        await release();
        await waitFor(() => expect(first.onChange).toHaveBeenLastCalledWith(['t-b.pdf', 'a.pdf']));
        cleanup();
        const second = controlled(['a.pdf'], (props) => (
            <FileUploadField component={{ ...photos, appendFiles: true }} target={posts} {...props} />
        ));
        choose(pdf('c.pdf'));
        await waitFor(() => expect(screen.getByRole('progressbar', { name: 'Uploading c.pdf' })).toBeTruthy());
        await release();
        await waitFor(() => expect(second.onChange).toHaveBeenLastCalledWith(['a.pdf', 't-c.pdf']));
    });

    it('takes no more files than maxFiles, and uploads maxParallelUploads of them at once', async () => {
        const { request, release } = serve();
        const decks = { ...base, name: 'decks', multiple: true, maxFiles: 3, maxParallelUploads: 1 };
        const { onChange } = controlled(['a.pdf'], (props) => (
            <FileUploadField component={decks} target={posts} {...props} />
        ));
        expect(screen.getByText('Up to 3 files.')).toBeTruthy();
        choose(pdf('b.pdf'), pdf('c.pdf'), pdf('d.pdf'));
        expect(screen.queryByText('d.pdf')).toBeNull();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        // The list is full, so the drop zone is gone while the two upload.
        expect(screen.queryByText('browse')).toBeNull();
        await release();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(2));
        await release();
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(['t-c.pdf', 't-b.pdf', 'a.pdf']));
    });

    it('uploads a pasted file unless withoutPasting', async () => {
        // jsdom has no ClipboardEvent, which File Input takes a paste as.
        vi.stubGlobal('ClipboardEvent', class extends Event {});
        const { request, release } = serve();
        const decks = { ...base, name: 'decks', multiple: true };
        const paste = () =>
            fireEvent.paste(screen.getByText('browse'), {
                clipboardData: {
                    files: [pdf('pasted.pdf')],
                    items: [{ kind: 'file', type: 'application/pdf', getAsFile: () => pdf('pasted.pdf') }],
                    types: ['Files'],
                    getData: () => '',
                },
            });
        controlled([], (props) => <FileUploadField component={decks} target={posts} {...props} />);
        paste();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        await release();
        cleanup();
        controlled([], (props) => (
            <FileUploadField component={{ ...decks, withoutPasting: true }} target={posts} {...props} />
        ));
        paste();
        expect(screen.queryByRole('progressbar')).toBeNull();
        expect(request).toHaveBeenCalledTimes(1);
        vi.unstubAllGlobals();
    });

    it("replaces a single file that the field holds, through a Replace button that the field's label names", async () => {
        const { request, release } = serve();
        const { onChange } = controlled('covers/old.png', (props) => (
            <FileUploadField component={cover} target={posts} {...props} />
        ));
        const replace = screen.getByText('Replace');
        expect(replace.id).toBe('title');
        // P72: a control at the coarse pointer's height on the card, its label in the foreground over the zone's muted
        // hint, where it read as disabled.
        expect([...replace.classList]).toEqual(
            expect.arrayContaining(['h-control-sm', 'bg-card', 'text-foreground', 'dark:bg-transparent']),
        );
        // The label names the button, so a press on it opens the picker.
        expect(screen.getByRole('button', { name: 'Cover' })).toBe(replace);
        choose(new File(['png'], 'new.png', { type: 'image/png' }));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        // While the new file uploads, the zone takes no other.
        expect(screen.queryByText('Replace')).toBeNull();
        await release();
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('t-new.png'));
        expect(screen.getByText('Replace')).toBeTruthy();
    });

    it("refuses a file of a type that the field doesn't take, and says which", async () => {
        const request = vi.fn();
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        controlled([], (props) => (
            <FileUploadField
                component={{ ...base, name: 'decks', multiple: true, acceptedFileTypes: ['application/pdf'] }}
                target={posts}
                {...props}
            />
        ));
        choose(new File(['txt'], 'notes.txt', { type: 'text/plain' }), pdf('deck.pdf'));
        expect((await screen.findByRole('alert')).textContent).toBe("notes.txt isn't a type that this field takes.");
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        expect((request.mock.calls[0][0] as { data: FormData }).data.get('file')).toMatchObject({ name: 'deck.pdf' });
    });

    it("says a single file's largest size, and the bounds and shape of an image, before a file is chosen", () => {
        controlled(null, (props) => (
            <FileUploadField
                component={{
                    ...cover,
                    maxSize: 2048,
                    imageDimensions: { minWidth: 640 },
                    imageAspectRatio: { width: 16, height: 9 },
                }}
                target={posts}
                {...props}
            />
        ));
        expect(screen.getByText('Up to 2048 KB.')).toBeTruthy();
        expect(screen.getByText('An aspect ratio of 16:9.')).toBeTruthy();
        expect(screen.getByText('At least 640 px wide.')).toBeTruthy();
    });

    it('shows stored files under their names, with links that download and open them, and no remove button', () => {
        const slides = {
            ...base,
            name: 'slides',
            multiple: true,
            downloadable: true,
            openable: true,
            withoutDeleting: true,
            fileNamesField: 'slide_names',
        };
        controlled(['slides/x1.pdf'], (props) => (
            <FileUploadField
                component={slides}
                target={posts}
                urls={{ 'slides/x1.pdf': '/storage/slides/x1.pdf' }}
                names={{ 'slides/x1.pdf': 'Async Rust.pdf' }}
                {...props}
            />
        ));
        const download = screen.getByRole('link', { name: 'Download Async Rust.pdf' });
        expect([download.getAttribute('href'), download.getAttribute('download')]).toEqual([
            '/storage/slides/x1.pdf',
            'Async Rust.pdf',
        ]);
        const open = screen.getByRole('link', { name: 'Open Async Rust.pdf' });
        expect([open.getAttribute('target'), open.getAttribute('rel')]).toEqual(['_blank', 'noopener noreferrer']);
        expect(screen.queryByRole('button', { name: 'Remove Async Rust.pdf' })).toBeNull();
    });

    it("sets a held portrait's remove button on its corner, level with the drop zone beside it", () => {
        const avatar = { ...base, name: 'avatar', label: 'Avatar', image: true, avatar: true };
        controlled('avatars/me.png', (props) => (
            <FileUploadField
                component={avatar}
                target={{ page: 'profile' }}
                urls={{ 'avatars/me.png': '/storage/avatars/me.png' }}
                {...props}
            />
        ));
        const tray = screen.getByRole('button', { name: 'Remove me.png' }).parentElement!;
        expect(tray.className.split(' ')).toEqual(expect.arrayContaining(['absolute', '-end-1', '-bottom-1']));
        // P72: on the page's grey, the tray read as a hole in the portrait beside the drop zone's Replace on the card.
        expect(tray.className.split(' ')).toEqual(
            expect.arrayContaining(['bg-card', 'in-data-halogen-modal:bg-popover', 'in-data-halogen-sheet:bg-popover']),
        );
        expect(tray.className.split(' ')).not.toContain('bg-background');
        const portrait = tray.closest('li')!;
        expect(portrait.className.split(' ')).toContain('relative');
        expect(portrait.closest('ul')!.parentElement!.className.split(' ')).toContain('items-center');
    });

    it('opens the image editor for an image, whose row holds its place, and skipping it uploads nothing', async () => {
        const { request } = serve();
        URL.createObjectURL = vi.fn(() => 'blob:photo');
        URL.revokeObjectURL = vi.fn();
        const avatar = { ...base, name: 'avatar', label: 'Avatar', image: true, imageEditor: true, avatar: true };
        controlled(null, (props) => <FileUploadField component={avatar} target={{ page: 'profile' }} {...props} />);
        choose(new File(['png'], 'me.png', { type: 'image/png' }));
        expect(screen.getByText('Cropping me.png').getAttribute('role')).toBe('status');
        const dialog = await screen.findByRole('dialog', { name: 'Crop me.png' });
        expect(dialog.querySelector('img')?.getAttribute('src')).toBe('blob:photo');
        fireEvent.click(screen.getByRole('button', { name: 'Skip' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(screen.queryByText('Cropping me.png')).toBeNull();
        expect(screen.getByText('browse')).toBeTruthy();
        expect(request).not.toHaveBeenCalled();
    });

    it('offers the accepted types in the picker', () => {
        expect(accepted(['application/pdf', 'csv', '.txt'], false)).toBe('application/pdf,.csv,.txt');
        expect(accepted([], true)).toBe('image/*');
        expect(accepted([], false)).toBeUndefined();
    });
});

describe('RichEditorField', () => {
    const body = {
        ...base,
        name: 'body',
        label: 'Body',
        nullable: true,
        toolbarButtons: [['bold', 'link'], ['horizontalRule', 'attachFiles'], ['undo']] as RichEditor['toolbarButtons'],
        fileAttachmentsAcceptedFileTypes: ['image/png'],
        fileAttachmentsMaxSize: 1,
    } satisfies RichEditor;

    it('shows the HTML, writes what the toolbar changes, and takes a value from elsewhere', async () => {
        const { onChange, set } = controlled('<p>Hello</p>', (props) => (
            <RichEditorField component={body} {...props} />
        ));
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        expect(editor.innerHTML).toContain('<p>Hello</p>');
        expect(screen.getByRole('toolbar', { name: 'Formatting of Body' })).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Bold' }).getAttribute('aria-pressed')).toBe('false');
        fireEvent.click(screen.getByRole('button', { name: 'Horizontal rule' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<hr>')));
        set('<p>Reset</p>');
        await waitFor(() => expect(editor.innerHTML).toContain('<p>Reset</p>'));
        set(null);
        await waitFor(() => expect(editor.textContent).toBe(''));
    });

    it('looks and reads as read-only and as disabled, without a toolbar, as the other controls do', async () => {
        const look = async (component: RichEditor, disabled = false) => {
            controlled('<p>Hello</p>', (props) => <RichEditorField component={component} {...props} />, { disabled });
            const editor = await screen.findByRole('textbox', { name: 'Body' });
            const state = {
                frame: editor.closest('.rounded-lg')!.className,
                disabled: editor.getAttribute('aria-disabled'),
                readOnly: editor.getAttribute('aria-readonly'),
                editable: editor.getAttribute('contenteditable'),
                toolbar: screen.queryByRole('toolbar') !== null,
                minHeight: editor.style.minHeight,
            };
            cleanup();
            return state;
        };
        const readOnly = await look({ ...body, readOnly: true });
        expect(readOnly).toMatchObject({ disabled: null, readOnly: 'true', editable: 'false', toolbar: false });
        expect(readOnly.frame).toContain('border-dashed');
        const disabled = await look(body, true);
        expect(disabled).toMatchObject({ disabled: 'true', readOnly: null, editable: 'false', toolbar: false });
        // Its body has the field's surface, as the other disabled controls do, rather than an inset slab.
        expect(disabled.frame).toContain('bg-transparent!');
        expect(disabled.frame).not.toContain('bg-inset');
        expect(disabled.frame).not.toContain('opacity-50');
        // A locked editor is as tall as its text, with no room kept for writing.
        expect([readOnly.minHeight, disabled.minHeight]).toEqual(['', '']);
        expect((await look(body)).minHeight).toBe('10rem');
    });

    it('attaches an uploaded image with its token, and keeps one too large from uploading', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        URL.createObjectURL = vi.fn(() => 'blob:preview');
        const end = vi.fn();
        const { onChange } = controlled(null, (props) => (
            <RichEditorField component={body} target={{ resource: 'posts' }} trackUpload={() => end} {...props} />
        ));
        await screen.findByRole('textbox', { name: 'Body' });
        const input = document.querySelector<HTMLInputElement>('input[type=file]')!;
        expect(input.accept).toBe('image/png');
        const large = new File(['x'.repeat(2048)], 'large.png', { type: 'image/png' });
        fireEvent.change(input, { target: { files: [large] } });
        expect((await screen.findByRole('alert')).textContent).toBe('The file is larger than 1 KB.');
        expect(request).not.toHaveBeenCalled();
        fireEvent.change(input, { target: { files: [new File(['png'], 'a.png', { type: 'image/png' })] } });
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('data-id="tok"')));
        const sent = request.mock.calls[0][0] as { data: FormData };
        expect([sent.data.get('resource'), sent.data.get('field')]).toEqual(['posts', 'body']);
        expect(end).toHaveBeenCalledTimes(1);
    });

    const article = {
        ...body,
        toolbarButtons: [
            ['bold', { label: 'Heading', tools: ['h2', 'h3'], textualButtons: true }],
            ['textColor', 'table', 'details'],
            ['undo'],
        ],
        textColors: [{ name: 'red', label: 'Red', color: '#dc2626', darkColor: '#f87171' }],
    } satisfies RichEditor;

    async function choose(trigger: string, item: string, role = 'menuitem') {
        await act(async () => fireEvent.click(screen.getByRole('button', { name: trigger })));
        const option = await screen.findByRole(role, { name: item });
        await act(async () => fireEvent.click(option));
    }

    it('runs the tools of a dropdown and colors the text from its menu', async () => {
        const { onChange } = controlled('<p>Hello</p>', (props) => <RichEditorField component={article} {...props} />);
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        expect(screen.queryByRole('button', { name: 'Heading 2' })).toBeNull();
        await choose('Heading', 'Heading 2', 'menuitemcheckbox');
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<h2>Hello</h2>')));

        act(() => {
            editor.focus();
            document.getSelection()?.selectAllChildren(editor.querySelector('h2')!);
            document.dispatchEvent(new Event('selectionchange'));
        });
        await choose('Text color', 'Red', 'menuitemradio');
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /^<h2><span data-color="red" style="color: light-dark\(.+\);?">Hello<\/span><\/h2>/,
                ),
            ),
        );
    });

    it('inserts a table and a collapsible section, whose toggle is named', async () => {
        const { onChange } = controlled(null, (props) => <RichEditorField component={article} {...props} />);
        await screen.findByRole('textbox', { name: 'Body' });
        fireEvent.click(screen.getByRole('button', { name: 'Table' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<table')));
        expect(screen.getByRole('button', { name: 'Table' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(screen.getByRole('button', { name: 'Collapsible section' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<details>')));
        const toggle = await screen.findByRole('button', { name: 'Expand the section' });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
    });

    it("moves the groups that don't fit the toolbar's width into its overflow menu", async () => {
        const width = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            return { width: this.dataset.group ? 100 : 32 } as DOMRect;
        });
        const room = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(250);
        controlled('<p>Hello</p>', (props) => <RichEditorField component={article} {...props} />);
        await screen.findByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(screen.queryByRole('button', { name: 'Undo' })).toBeNull());
        expect(screen.getByRole('button', { name: 'Table' })).toBeTruthy();
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'More formatting' })));
        const undo = await screen.findByRole('menuitem', { name: 'Undo' });
        expect(undo.getAttribute('aria-disabled')).toBe('true');
        width.mockRestore();
        room.mockRestore();
    });

    const letter = {
        ...body,
        toolbarButtons: [['bold'], ['customBlocks', 'mergeTags']],
        customBlocks: [{ id: 'quote', label: 'Quote' }],
        mentions: true,
        mergeTags: [{ name: 'first_name', label: 'First name' }],
    } satisfies RichEditor;

    it('inserts a merge tag from its menu, by its name', async () => {
        const { onChange } = controlled('<p>Hi</p>', (props) => (
            <RichEditorField component={letter} resourceUrl="/admin/issues" {...props} />
        ));
        await screen.findByRole('textbox', { name: 'Body' });
        await choose('Insert a merge tag', 'First name');
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringContaining('<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>'),
            ),
        );
    });

    it('shows a custom block as the server previews it, and inserts one through its form', async () => {
        const posted: string[] = [];
        const request = vi.fn(async ({ method, url }: { method: string; url: string }) => {
            if (method === 'get') {
                const form = { components: [], columns: null };
                return { status: 200, data: JSON.stringify({ heading: 'Quote', form }), headers: {} };
            }
            posted.push(url);
            return { status: 200, data: '{"config":{"source":"Ada"},"preview":"<aside>Ada</aside>"}', headers: {} };
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const stored =
            '<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;}"></div>';
        const { onChange } = controlled(stored, (props) => (
            <RichEditorField component={letter} resourceUrl="/admin/posts" {...props} />
        ));
        expect((await screen.findByText('Ada')).tagName).toBe('ASIDE');
        expect(screen.getByRole('button', { name: 'Edit the Quote' })).toBeTruthy();
        await choose('Insert a block', 'Quote');
        const dialog = await screen.findByRole('dialog', { name: 'Quote' });
        await act(async () => fireEvent.click(await within(dialog).findByRole('button', { name: 'Apply' })));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /(<div data-type="customBlock" data-id="quote" data-config="\{&quot;source&quot;:&quot;Ada&quot;\}"><\/div>.*){2}/,
                ),
            ),
        );
        // The stored block is previewed as it is, and the inserted one through its form's rules.
        expect(posted).toEqual([
            '/admin/posts/fields/body/blocks/quote/preview',
            '/admin/posts/fields/body/blocks/quote',
        ]);
    });

    /** Types `text` into the rich editor at its caret, as a person's typing reaches TipTap: as one transaction. */
    function typeInEditor(editor: HTMLElement, text: string) {
        act(() => {
            editor.focus();
            (editor as HTMLElement & { editor: Editor }).editor.commands.insertContent(text);
        });
    }

    it('mentions a record that the server finds, chosen with Enter, in one paragraph', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const { onChange } = controlled('<p>Hi</p>', (props) => (
            <RichEditorField component={letter} resourceUrl="/admin/posts" {...props} />
        ));
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        act(() => (editor as HTMLElement & { editor: Editor }).editor.commands.focus('end'));
        typeInEditor(editor, ' @an');
        const option = await screen.findByRole('option', { name: 'Ann' });
        expect(screen.getByRole('listbox', { name: 'Suggestions' })).toBeTruthy();
        expect(option.closest('[popover]')).toBeTruthy();
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts/fields/body/mentions' }));
        await act(async () => fireEvent.keyDown(editor, { key: 'Enter' }));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /^<p>Hi <span data-type="mention" data-id="7" data-label="Ann"[^>]*>@Ann<\/span> <\/p>$/,
                ),
            ),
        );
    });

    it('closes the suggestions on Escape and keeps what was typed', async () => {
        const { onChange } = controlled('<p></p>', (props) => (
            <RichEditorField component={letter} resourceUrl="/admin/issues" {...props} />
        ));
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        typeInEditor(editor, '{{fi');
        expect(await screen.findByRole('option', { name: 'First name' })).toBeTruthy();
        await act(async () => fireEvent.keyDown(editor, { key: 'Escape' }));
        await waitFor(() => expect(screen.queryByRole('option', { name: 'First name' })).toBeNull());
        expect(onChange).toHaveBeenLastCalledWith('<p>{{fi</p>');
    });

    it('inserts a merge tag typed after {{, matched by its name', async () => {
        const { onChange } = controlled('<p></p>', (props) => (
            <RichEditorField component={letter} resourceUrl="/admin/issues" {...props} />
        ));
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        typeInEditor(editor, '{{first_');
        await act(async () => fireEvent.click(await screen.findByRole('option', { name: 'First name' })));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringContaining('<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>'),
            ),
        );
    });

    it('shows attached images from their URLs', () => {
        const urls = { 'attachments/a.png': 'https://cdn.test/a.png' };
        expect(toContent('<p><img data-id="attachments/a.png"></p>', urls)).toBe(
            '<p><img data-id="attachments/a.png" src="https://cdn.test/a.png"></p>',
        );
        expect(toContent('<p>Plain</p>', urls)).toBe('<p>Plain</p>');
        expect(toContent(null, urls)).toBe('');
        const document = { type: 'doc', content: [{ type: 'image', attrs: { id: 'attachments/a.png' } }] };
        expect(toContent(document, urls)).toEqual({
            type: 'doc',
            content: [{ type: 'image', attrs: { id: 'attachments/a.png', src: 'https://cdn.test/a.png' } }],
        });
    });
});

describe('MarkdownEditorField', () => {
    const notes = {
        ...base,
        name: 'notes',
        label: 'Notes',
        nullable: true,
        toolbarButtons: [['bold', 'link'], ['heading', 'table'], ['undo']] as MarkdownEditor['toolbarButtons'],
    } satisfies MarkdownEditor;

    it('writes the Markdown as typed, wraps the selection from the toolbar, and clears to null', () => {
        const { onChange } = controlled('', (props) => <MarkdownEditorField component={notes} {...props} />);
        const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
        expect(screen.getByRole('toolbar', { name: 'Formatting of Notes' })).toBeTruthy();
        fireEvent.change(textarea, { target: { value: 'Hello world' } });
        expect(onChange).toHaveBeenLastCalledWith('Hello world');
        textarea.setSelectionRange(6, 11);
        fireEvent.click(screen.getByRole('button', { name: 'Bold' }));
        expect(onChange).toHaveBeenLastCalledWith('Hello **world**');
        expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([8, 13]);
        fireEvent.keyDown(textarea, { key: 'b', ctrlKey: true });
        expect(onChange).toHaveBeenLastCalledWith('Hello world');
        fireEvent.change(textarea, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('attaches an uploaded image as Markdown with its token, which the preview shows from the file', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        URL.createObjectURL = vi.fn(() => 'blob:shot');
        const end = vi.fn();
        const attaching = {
            ...notes,
            toolbarButtons: [['bold', 'attachFiles']],
            fileAttachmentsAcceptedFileTypes: ['image/png'],
        } satisfies MarkdownEditor;
        const { onChange } = controlled('Look', (props) => (
            <MarkdownEditorField
                component={attaching}
                target={{ resource: 'comments' }}
                trackUpload={() => end}
                {...props}
            />
        ));
        const textarea = screen.getByLabelText<HTMLTextAreaElement>('Notes');
        textarea.setSelectionRange(4, 4);
        fireEvent.click(screen.getByRole('button', { name: 'Attach images' }));
        const input = document.querySelector<HTMLInputElement>('input[type=file]')!;
        expect(input.accept).toBe('image/png');
        fireEvent.change(input, { target: { files: [new File(['png'], 'shot.png', { type: 'image/png' })] } });
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('Look\n![shot.png](tok)\n'));
        const sent = request.mock.calls[0][0] as { data: FormData };
        expect([sent.data.get('resource'), sent.data.get('field')]).toEqual(['comments', 'notes']);
        expect(end).toHaveBeenCalledTimes(1);
        fireEvent.click(screen.getByRole('tab', { name: 'Preview' }));
        expect((await screen.findByRole('img', { name: 'shot.png' })).getAttribute('src')).toBe('blob:shot');
    });

    it('attaches nothing without a target', () => {
        const attaching = { ...notes, toolbarButtons: [['bold', 'attachFiles']] } satisfies MarkdownEditor;
        controlled('', (props) => <MarkdownEditorField component={attaching} {...props} />);
        expect(screen.queryByRole('button', { name: 'Attach images' })).toBeNull();
    });

    it('previews the Markdown sanitized', async () => {
        controlled('# Plan\n\n<img src=x onerror="alert(1)"> **bold**', (props) => (
            <MarkdownEditorField component={notes} {...props} />
        ));
        fireEvent.click(screen.getByRole('tab', { name: 'Preview' }));
        const heading = await screen.findByRole('heading', { name: 'Plan' });
        const preview = heading.parentElement!;
        expect(preview.querySelector('strong')?.textContent).toBe('bold');
        expect(preview.querySelector('img')?.hasAttribute('onerror')).toBe(false);
    });

    it('edits the lines a block covers, and toggles a block off', () => {
        expect(markdownEdit('one\ntwo', 1, 5, 'orderedList')).toMatchObject({
            from: 0,
            to: 7,
            insert: '1. one\n2. two',
        });
        expect(markdownEdit('- one\n- two', 0, 11, 'bulletList')).toMatchObject({ insert: 'one\ntwo' });
        expect(markdownEdit('Title', 2, 2, 'heading')).toMatchObject({ insert: '## Title', select: [8, 8] });
        expect(markdownEdit('see', 0, 3, 'link')).toMatchObject({ insert: '[see]()', select: [6, 6] });
        expect(markdownEdit('a', 1, 1, 'codeBlock')).toMatchObject({ from: 0, to: 1, insert: '```\na\n```' });
        expect(markdownEdit('Intro', 5, 5, 'table').insert).toBe('\n\n|  |  |\n| --- | --- |\n|  |  |\n');
        expect(renderMarkdown('<a href="javascript:alert(1)">x</a>')).toBe('<p><a>x</a></p>\n');
    });
});
