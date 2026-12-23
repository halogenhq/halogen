import { colorClass } from '@halogenhq/core';
import { describe, expect, it } from 'vitest';
import { cn } from '@/lib/cn';

describe('cn', () => {
    it('merges the classes that one property takes', () => {
        expect(cn('h-8 px-2 text-sm', 'h-9 text-base')).toBe('px-2 h-9 text-base');
        expect(cn('text-sm', 'text-muted-foreground')).toBe('text-sm text-muted-foreground');
    });

    it("keeps the last colour's tone alone, whatever its role", () => {
        expect(cn(colorClass('primary', 'solid'), colorClass('danger', 'solid'))).toBe(colorClass('danger', 'solid'));
        const custom = cn(colorClass('danger', 'text'), colorClass('custom:brand-2', 'solid')).split(' ');
        expect(custom).toContain('custom-color-brand-2');
        expect(custom).not.toContain('color-danger');
        expect(custom).not.toContain('text-(--tone-text)');
    });
});
