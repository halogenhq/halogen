/** @module @internal */

// `@halogenhq/core/import`: how an import's dialog reads the header row of the file that the user picks, and which of
// its headers each of the import's columns reads. Only a renderer's import dialog imports it, so it stays out of the
// panel's shell chunk.
import { isBlankText, trim } from './whitespace';
import type { ImportColumn, Importer } from './contract.gen';

// How much of a file the dialog reads for its header row.
export const IMPORT_HEADER_BYTES = 64 * 1024;

// The separators that the server tells apart.
const SEPARATORS = [',', ';', '\t', '|'];

// The server alone reads a workbook's headers.
export function isWorkbook(name: string): boolean {
    return name.toLowerCase().endsWith('.xlsx');
}

// As the server reads them: UTF-8 or UTF-16 by the byte order mark, UTF-8 when the text reads as UTF-8, and the
// importer's `csvEncoding` or Windows-1252 otherwise, without the quote that keeps a cell from running as a formula. The header is the row after
// the importer's `headerOffset` rows that aren't blank. A header that the file has twice is there once, and an empty one
// isn't.
export function importHeaders(bytes: Uint8Array, importer: Pick<Importer, 'csvEncoding' | 'headerOffset'>): string[] {
    const rows = lines(decode(bytes, importer.csvEncoding ?? 'windows-1252')).filter((line) => !isBlankText(line));
    const line = rows[importer.headerOffset ?? 0];
    if (line === undefined) {
        return [];
    }
    const cells = split(line, separator(line)).map((cell) => cell.replace(/^'(?='*[=+\-@\t\r\n])/, ''));
    const names = cells.map(trim);
    return cells.filter((cell, index) => !isBlankText(cell) && names.indexOf(names[index]) === index);
}

// The column's label, its name or one of its guesses, ignoring case.
export function guessHeader(column: ImportColumn, headers: string[]): string | undefined {
    const names = [column.label, column.name, ...(column.guesses ?? [])].map((name) => trim(name).toLowerCase());
    return headers.find((header) => names.includes(trim(header).toLowerCase()));
}

// `''` stands for a column that the user leaves out. One with neither a pick nor a guess stays out of the mapping, so
// that the server, which reads every kind of file, finds its header by the same rules.
export function importMapping(
    importer: Importer,
    headers: string[],
    picked: Record<string, string>,
): Record<string, string> {
    return Object.fromEntries(
        importer.columns.flatMap((column) => {
            const header = picked[column.name] ?? guessHeader(column, headers);
            return header === undefined ? [] : [[column.name, header]];
        }),
    );
}

function decode(bytes: Uint8Array, otherwise: string): string {
    const [encoding, mark] =
        bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf
            ? ['utf-8', 3]
            : bytes[0] === 0xff && bytes[1] === 0xfe
              ? ['utf-16le', 2]
              : bytes[0] === 0xfe && bytes[1] === 0xff
                ? ['utf-16be', 2]
                : [undefined, 0];
    const body = bytes.subarray(mark);
    if (encoding) {
        return new TextDecoder(encoding).decode(body, { stream: true });
    }
    try {
        // The start of a file may cut a character short, which a stream leaves for the next chunk.
        return new TextDecoder('utf-8', { fatal: true }).decode(body, { stream: true });
    } catch {
        const text = new TextDecoder(otherwise).decode(body, { stream: true });
        // It writes a letter's tone mark apart from the letter.
        return otherwise === 'windows-1258' ? text.normalize('NFC') : text;
    }
}

// A quoted cell keeps its line breaks in its line.
function lines(text: string): string[] {
    const found: string[] = [];
    let line = '';
    let quoted = false;
    for (const char of text) {
        if (char === '"') {
            quoted = !quoted;
        }
        if ((char === '\n' || char === '\r') && !quoted) {
            found.push(line);
            line = '';
        } else {
            line += char;
        }
    }
    found.push(line);
    return found;
}

// The one that the line holds most outside quotes, the first of them on a tie, or a comma.
function separator(line: string): string {
    const counts = SEPARATORS.map(() => 0);
    let quoted = false;
    for (const char of line) {
        if (char === '"') {
            quoted = !quoted;
        } else if (!quoted && SEPARATORS.includes(char)) {
            counts[SEPARATORS.indexOf(char)]++;
        }
    }
    const most = Math.max(...counts);
    return most === 0 ? ',' : SEPARATORS[counts.indexOf(most)];
}

// As RFC 4180 quotes the cells.
function split(line: string, separator: string): string[] {
    const cells: string[] = [];
    let cell = '';
    let quoted = false;
    for (let index = 0; index < line.length; index++) {
        const char = line[index];
        if (quoted && char === '"' && line[index + 1] === '"') {
            cell += '"';
            index++;
        } else if (char === '"' && (quoted || cell === '')) {
            quoted = !quoted;
        } else if (char === separator && !quoted) {
            cells.push(cell);
            cell = '';
        } else {
            cell += char;
        }
    }
    cells.push(cell);
    return cells;
}
