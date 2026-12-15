import { describe, expect, it } from 'vitest';
import { characterCount, hasError, showsRequiredMark, validatesOnBlur } from './field-text';

describe('showsRequiredMark', () => {
    it('marks a required field unless it opts out or hides its label', () => {
        expect(showsRequiredMark({ required: true })).toBe(true);
        expect(showsRequiredMark({ required: false })).toBe(false);
        expect(showsRequiredMark({ required: true, withoutRequiredMark: true })).toBe(false);
        expect(showsRequiredMark({ required: true, hiddenLabel: true })).toBe(false);
    });
});

describe('characterCount', () => {
    it('counts code points, as the server does', () => {
        expect(characterCount('Rust')).toBe(4);
        expect(characterCount('Tiếng Việt')).toBe(10);
        expect(characterCount('🦀🦀')).toBe(2);
        expect(characterCount(null)).toBe(0);
        expect(characterCount(42)).toBe(0);
        expect(characterCount(undefined)).toBe(0);
    });
});

describe('validatesOnBlur', () => {
    it('validates a live field on the create and edit pages only', () => {
        expect(validatesOnBlur({ liveValidation: true }, 'create')).toBe(true);
        expect(validatesOnBlur({ liveValidation: true }, 'edit')).toBe(true);
        expect(validatesOnBlur({ liveValidation: true }, 'view')).toBe(false);
        expect(validatesOnBlur({}, 'edit')).toBe(false);
    });
});

describe('hasError', () => {
    it("holds for a field's own error, or one of its items'", () => {
        expect(hasError({ title: 'Required' }, 'title')).toBe(true);
        expect(hasError({ 'speakers.0.name': 'Required' }, 'speakers')).toBe(true);
        expect(hasError({ speakersNote: 'Required' }, 'speakers')).toBe(false);
        expect(hasError({}, 'title')).toBe(false);
    });
});
