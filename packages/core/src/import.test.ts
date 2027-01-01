import { describe, expect, it } from 'vitest';
import { guessHeader, importHeaders, importMapping, isWorkbook } from './import';
import type { ImportColumn, Importer } from './contract.gen';
import encodings from '../../../conformance/vectors/csv-encodings.json';
import vector from '../../../conformance/vectors/imports.json';

const bytes = (text: string) => new TextEncoder().encode(text);

const importer: Importer = {
    columns: [
        { name: 'email', label: 'Email', requiredMapping: true, guesses: ['E-mail', 'Email address'] },
        { name: 'first_name', label: 'First name' },
        { name: 'last_name', label: 'Last name' },
    ],
    maxRows: 10_000,
};

describe('importHeaders', () => {
    it('reads the first row of the file, quoted as a spreadsheet saves it', () => {
        expect(importHeaders(bytes('﻿Email,"Name, full","Say ""hi"""\r\nann@example.com,Ann,hi\r\n'), {})).toEqual([
            'Email',
            'Name, full',
            'Say "hi"',
        ]);
        expect(importHeaders(bytes('Email\nann@example.com'), {})).toEqual(['Email']);
    });

    it('leaves out the quote that keeps a cell from running as a formula', () => {
        expect(importHeaders(bytes("'@handle,\"'=1+1\",''-5,'t Hooft,'\n"), {})).toEqual([
            '@handle',
            '=1+1',
            "'-5",
            "'t Hooft",
            "'",
        ]);
    });

    it('splits the header at the separator that it holds most outside quotes', () => {
        expect(importHeaders(bytes('E-mail;"First; name";Last name\nann@example.com;Ann;Tran'), {})).toEqual([
            'E-mail',
            'First; name',
            'Last name',
        ]);
        expect(importHeaders(bytes('Email\tName|alias\nann@example.com\tAnn'), {})).toEqual(['Email', 'Name|alias']);
    });

    it('skips the rows above the header, blank rows aside', () => {
        expect(
            importHeaders(bytes('Sign-ups, Hanoi\n\n\nEmail,First name\nann@example.com,Ann'), { headerOffset: 1 }),
        ).toEqual(['Email', 'First name']);
    });

    it('reads a file as Excel saves it on Windows, or as UTF-16 by its byte order mark', () => {
        expect(importHeaders(new Uint8Array([0x50, 0x72, 0xe9, 0x6e, 0x6f, 0x6d, 0x0a]), {})).toEqual(['Prénom']);
        const utf16 = new Uint8Array([0xff, 0xfe, ...[...'Email,Name\n'].flatMap((char) => [char.charCodeAt(0), 0])]);
        expect(importHeaders(utf16, {})).toEqual(['Email', 'Name']);
    });

    it.each([
        ...encodings.encodings.map((each) => ({ ...each, csvEncoding: each.name })),
        // The server refuses a file with a byte that its encoding has no character for.
        ...encodings.files.filter((each) => each.text !== null),
    ])('reads $name', ({ bytes, text, csvEncoding }) => {
        expect(
            importHeaders(
                Uint8Array.from(bytes.match(/../g) ?? [], (byte) => Number.parseInt(byte, 16)),
                { csvEncoding },
            ),
        ).toEqual([text]);
    });

    it('keeps a character that the dialog reads only the start of', () => {
        const name = bytes('Tên,Họ\n');
        expect(importHeaders(name.subarray(0, name.length - 2), {})).toEqual(['Tên', 'H']);
    });

    it('leaves out an empty header, and one that it has already', () => {
        expect(importHeaders(bytes('Email,,Name, ,Name ,name\n'), {})).toEqual(['Email', 'Name', 'name']);
    });

    it('finds no headers in an empty file', () => {
        expect(importHeaders(bytes(''), {})).toEqual([]);
        expect(importHeaders(bytes(' , \n'), {})).toEqual([]);
    });
});

describe('guessHeader', () => {
    it("matches a column's label, name or guesses, ignoring case", () => {
        const [email, first] = importer.columns;
        expect(guessHeader(email, ['Name', ' e-MAIL '])).toBe(' e-MAIL ');
        expect(guessHeader(first, ['first_name'])).toBe('first_name');
        expect(guessHeader(first, ['Given name'])).toBeUndefined();
    });

    it.each(vector.headers.filter((each) => each.chosen === undefined))('reads $name', ({ header, column, reads }) => {
        // The server refuses one that the file has twice.
        const expected = typeof reads === 'number' ? header[reads] : reads === null ? undefined : header[0];
        expect(guessHeader(column as ImportColumn, header)).toBe(expected);
    });
});

describe('importMapping', () => {
    it("sends the user's picks and the dialog's guesses, and leaves the server the columns it found no header for", () => {
        expect(importMapping(importer, ['E-mail', 'Name', 'Surname'], { first_name: 'Name', last_name: '' })).toEqual({
            email: 'E-mail',
            first_name: 'Name',
            last_name: '',
        });
        expect(importMapping(importer, [], {})).toEqual({});
    });
});

describe('isWorkbook', () => {
    it('tells a workbook by its name', () => {
        expect(isWorkbook('Sign-ups.XLSX')).toBe(true);
        expect(isWorkbook('sign-ups.csv')).toBe(false);
    });
});
