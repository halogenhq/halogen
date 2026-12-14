// `@halogenhq/core/import`: how an import's dialog reads the header row of the file that the user picks, and which of
// its headers each of the import's columns reads. Only a renderer's import dialog imports it, so it stays out of the
// panel's shell chunk.
import { isBlankText, trim } from './whitespace';
import type { ImportColumn, Importer } from './contract.gen';

/** How much of a file the import's dialog reads for its header row. */
export const IMPORT_HEADER_BYTES = 64 * 1024;

/** The separators of a CSV file's cells, as the server tells them apart. */
const SEPARATORS = [',', ';', '\t', '|'];

/** Whether `name` is an Excel workbook's, whose headers the server alone reads. */
export function isWorkbook(name: string): boolean {
    return name.toLowerCase().endsWith('.xlsx');
}

/**
 * The cells of a CSV file's header row, as the server reads them from the start of the file: the text is UTF-8 or
 * UTF-16 by its byte order mark, UTF-8 when it reads as UTF-8, and Windows-1252 otherwise; the header is the row after
 * the importer's `headerOffset` rows that aren't blank; and the cells are separated by the comma, semicolon, tab or bar
 * that the header holds most outside quotes. A file without a header that holds text has none.
 */
export function importHeaders(bytes: Uint8Array, importer: Pick<Importer, 'headerOffset'>): string[] {
    const rows = lines(decode(bytes)).filter((line) => !isBlankText(line));
    const line = rows[importer.headerOffset ?? 0];
    if (line === undefined) {
        return [];
    }
    const cells = split(line, separator(line));
    return cells.some((cell) => !isBlankText(cell)) ? cells : [];
}

/**
 * The header of `headers` that `column` reads unless the user picks another: the one that is its label, its name or one
 * of its guesses, ignoring case, or none.
 */
export function guessHeader(column: ImportColumn, headers: string[]): string | undefined {
    const names = [column.label, column.name, ...(column.guesses ?? [])].map((name) => trim(name).toLowerCase());
    return headers.find((header) => names.includes(trim(header).toLowerCase()));
}

/**
 * The request's `mapping`: the header that the user picks for a column, `''` for one that they leave out, and the
 * dialog's guess for the others. A column with neither stays out of it, so that the server, which reads every kind of
 * file, finds its header by the same rules.
 */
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

function decode(bytes: Uint8Array): string {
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
        return new TextDecoder('windows-1252').decode(body);
    }
}

/** The lines of `text`, a quoted cell's line breaks kept in its line. */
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

/** The separator that `line` holds most outside quotes, the first of them on a tie, or a comma. */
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

/** The cells of `line`, as RFC 4180 quotes them. */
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
