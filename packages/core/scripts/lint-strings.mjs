// Fails when a user-facing string is written in TypeScript outside the `en` catalog, `lang/en.json`. Core's check runs
// it over core's sources, and each renderer's check over its own:
//
//     node scripts/lint-strings.mjs <directory>... [--skip <path>]...
//
// It reads the sources with TypeScript's parser, so it sees text, not types: a string is user-facing when it is text
// between tags, the value of a naming attribute such as `aria-label`, or a literal that reads as English words, outside
// a type, a comparison, a `case` or an array that `satisfies` an array of a property's type, such as
// `readonly BuiltinComponent['component'][]`, whose elements are names. A skipped path, a file or a directory, holds
// text that is localized elsewhere, such as a component registry's English defaults, which callers replace through
// props. TypeScript checks the keys that the sources look up (`MessageKey`), and each backend checks its own in its
// tests. Validation messages wait for the editions' translations (laravel-rust's U7), so that a form never mixes
// languages.
import { readFileSync, readdirSync } from 'node:fs';
import { relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import ts from 'typescript';

const catalog = relative(process.cwd(), fileURLToPath(new URL('../lang/en.json', import.meta.url)));
const { positionals: directories, values } = parseArgs({
    allowPositionals: true,
    options: { skip: { type: 'string', multiple: true, default: [] } },
});
const skipped = values.skip.map((path) => resolve(path));

const namingAttributes = new Set([
    'aria-label',
    'aria-description',
    'aria-valuetext',
    'alt',
    'label',
    'placeholder',
    'title',
]);
// Words, starting with a capital: "Save changes", "Deleted.", "Copy " in a template. A single lower-case word, a
// class list or a path doesn't match.
const prose = /^\s*[A-Z][a-z’']+(?:[\s,.!?…:;—-]+[A-Za-z’']*)*\s*$/;
const problems = [];

// Tests and the skipped paths are left out.
function sources(directory) {
    return readdirSync(directory, { withFileTypes: true, recursive: true })
        .filter((entry) => entry.isFile() && /\.[cm]?ts(?:x)?$/.test(entry.name) && !/\.test\./.test(entry.name))
        .map((entry) => resolve(entry.parentPath, entry.name))
        .filter((file) => !skipped.some((path) => file === path || file.startsWith(`${path}/`)));
}

// A literal isn't shown to the user in a type, a module specifier, a value compared against or matched by a `case`, the
// message of an error thrown for the developer, or a primitive's reason that a slot needs no focus or keys.
function isExempt(node) {
    for (let current = node.parent; current; current = current.parent) {
        if (ts.isTypeNode(current) || ts.isImportDeclaration(current) || ts.isExportDeclaration(current)) return true;
        if (ts.isNewExpression(current) && current.expression.getText().endsWith('Error')) return true;
        if (ts.isCaseClause(current) && current.expression === node) return true;
        // A UI SDK slot's `{ none: "why" }` tells the developer why another element takes its focus or keys.
        if (ts.isPropertyAssignment(current) && current.name.getText() === 'none') return true;
        if (ts.isBinaryExpression(current)) {
            const kind = current.operatorToken.kind;
            return [
                ts.SyntaxKind.EqualsEqualsEqualsToken,
                ts.SyntaxKind.ExclamationEqualsEqualsToken,
                ts.SyntaxKind.EqualsEqualsToken,
                ts.SyntaxKind.ExclamationEqualsToken,
            ].includes(kind);
        }
        if (ts.isArrayLiteralExpression(current)) {
            let outer = current.parent;
            while (ts.isAsExpression(outer) || ts.isParenthesizedExpression(outer)) outer = outer.parent;
            return ts.isSatisfiesExpression(outer) && isArrayOfNames(outer.type);
        }
        if (!ts.isParenthesizedExpression(current)) return false;
    }
    return false;
}

function isArrayOfNames(type) {
    const unwrapped = (node) =>
        ts.isParenthesizedTypeNode(node) ||
        (ts.isTypeOperatorNode(node) && node.operator === ts.SyntaxKind.ReadonlyKeyword)
            ? unwrapped(node.type)
            : node;
    const array = unwrapped(type);
    return ts.isArrayTypeNode(array) && ts.isIndexedAccessTypeNode(unwrapped(array.elementType));
}

function staticText(node) {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) return node.text;
    if (ts.isTemplateExpression(node))
        return [node.head.text, ...node.templateSpans.map((span) => span.literal.text)].join(' ');
    return null;
}

function lint(file) {
    const source = ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.Latest, true);
    const line = (node) => source.getLineAndCharacterOfPosition(node.getStart(source)).line + 1;
    const report = (node, message) => problems.push(`${relative(process.cwd(), file)}:${line(node)}: ${message}`);
    const visit = (node) => {
        if (ts.isJsxText(node) && /\p{L}/u.test(node.text)) {
            report(node, `text "${node.text.trim()}"`);
        } else if (ts.isJsxAttribute(node) && namingAttributes.has(node.name.getText(source)) && node.initializer) {
            const value = ts.isJsxExpression(node.initializer) ? node.initializer.expression : node.initializer;
            const text = value && staticText(value);
            if (text && /\p{L}/u.test(text)) report(node, `${node.name.getText(source)}="${text}"`);
            else if (value) visit(value);
            return;
        } else {
            const text = staticText(node);
            if (text !== null && prose.test(text) && !isExempt(node)) report(node, `string "${text}"`);
        }
        ts.forEachChild(node, visit);
    };
    visit(source);
}

directories.flatMap(sources).forEach(lint);

if (problems.length) {
    console.error(`Write user-facing text in ${catalog} and look it up by key:\n`);
    console.error(problems.join('\n'));
    process.exit(1);
}
