// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TextareaField from '@/components/fields/textarea.svelte';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('TextareaField', () => {
    it('shows the value and writes the text, or null when a nullable column is cleared', async () => {
        const component = { ...base, nullable: true };
        const { onChange } = controlled('Body', (props) => part(TextareaField, { component, ...props }));
        const textarea = screen.getByLabelText('Title');
        expect(textarea).toHaveProperty('value', 'Body');
        await fireEvent.input(textarea, 'Body text');
        expect(onChange).toHaveBeenLastCalledWith('Body text');
        await fireEvent.input(textarea, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('takes its width in characters and keeps Grammarly out when it asks', () => {
        const component = { ...base, cols: 60, withoutGrammarly: true };
        controlled('', (props) => part(TextareaField, { component, ...props }));
        const textarea = screen.getByLabelText('Title');
        expect(textarea.getAttribute('cols')).toBe('60');
        expect(textarea.style.width).toBe('calc(60ch + 2px + 1.25rem)');
        expect(textarea.getAttribute('data-gramm')).toBe('false');
        expect(textarea.getAttribute('data-enable-grammarly')).toBe('false');
    });
});
