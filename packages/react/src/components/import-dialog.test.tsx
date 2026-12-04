import { describe, expect, it } from 'vitest';
import { headerRow } from '@/components/import-dialog';

describe('headerRow', () => {
    it('reads the first row of the file, quoted as a spreadsheet saves it', () => {
        expect(headerRow('﻿Email,"Name, full","Say ""hi"""\r\nann@example.com,Ann,hi\r\n')).toEqual([
            'Email',
            'Name, full',
            'Say "hi"',
        ]);
        expect(headerRow('Email\nann@example.com')).toEqual(['Email']);
    });

    it('finds no headers in an empty file', () => {
        expect(headerRow('')).toEqual([]);
        expect(headerRow(' , \n')).toEqual([]);
    });
});
