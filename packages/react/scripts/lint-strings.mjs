// Fails when a user-facing string is written outside the `en` catalog, when the server looks up a key that the catalog
// lacks, or when the catalog has a message that nothing looks up. It reads the sources of the renderer and of core with
// TypeScript's parser, and the panel's HTTP layer and builders with a regular expression, so it sees text, not types: a
// string is user-facing when it is JSX text, the value of a naming attribute such as `aria-label`, or a literal that
// reads as English words, outside a type, a comparison or a `case`. TypeScript itself checks the renderer's keys
// (`MessageKey`), so a key counts as looked up wherever a literal spells it. Validation messages wait for
// laravel-rust's translations (U7), so that a form never mixes languages, and the console speaks to the developer.
import { readFileSync, readdirSync } from 'node:fs';
import { basename, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const root = fileURLToPath(new URL('../../..', import.meta.url));
const catalogPath = join(root, 'crates/halogen/resources/lang/en.json');
const catalog = JSON.parse(readFileSync(catalogPath, 'utf8'));
const sources = {
    typescript: [join(root, 'packages/react/src'), join(root, 'packages/core/src')],
    rust: join(root, 'crates/halogen/src'),
};
// The parts of the crate whose text reaches the panel's pages: its login pages, its HTTP layer, its messages and its
// builders' defaults.
const panelModules = ['auth', 'http', 'i18n', 'form', 'table', 'entries', 'export', 'import'];
// Modules whose messages are the host's, such as an action's label, but which look up the panel's too.
const lookupModules = ['action', 'activity_log', 'navigation'];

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
const plural = /\.(zero|one|two|few|many|other)$/;
const problems = [];
const literals = new Set();

function files(dir, extensions) {
    return readdirSync(dir, { withFileTypes: true, recursive: true })
        .filter((entry) => entry.isFile() && extensions.some((extension) => entry.name.endsWith(extension)))
        .map((entry) => join(entry.parentPath, entry.name));
}

function report(file, line, message) {
    problems.push(`${relative(root, file)}:${line}: ${message}`);
}

/**
 * Whether a literal isn't shown to the user: a type, a module specifier, a value compared against or matched by a
 * `case`, the message of an error thrown for the developer, or a primitive's reason that a slot needs no focus or keys.
 */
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
        if (!ts.isParenthesizedExpression(current)) return false;
    }
    return false;
}

function staticText(node) {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) return node.text;
    if (ts.isTemplateExpression(node))
        return [node.head.text, ...node.templateSpans.map((span) => span.literal.text)].join(' ');
    return null;
}

function lintReact(file) {
    const source = ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.Latest, true);
    const line = (node) => source.getLineAndCharacterOfPosition(node.getStart(source)).line + 1;
    const visit = (node) => {
        if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) literals.add(node.text);
        if (ts.isJsxText(node) && /\p{L}/u.test(node.text)) {
            report(file, line(node), `JSX text "${node.text.trim()}"`);
        } else if (ts.isJsxAttribute(node) && namingAttributes.has(node.name.getText(source)) && node.initializer) {
            const value = ts.isJsxExpression(node.initializer) ? node.initializer.expression : node.initializer;
            const text = value && staticText(value);
            if (text && /\p{L}/u.test(text)) report(file, line(node), `${node.name.getText(source)}="${text}"`);
            else if (value) visit(value);
            return;
        } else {
            const text = staticText(node);
            if (text !== null && prose.test(text) && !isExempt(node)) report(file, line(node), `string "${text}"`);
        }
        ts.forEachChild(node, visit);
    };
    visit(source);
}

function lintRust(file, checkProse = true) {
    // Unit tests assert on the catalog's English, so they are left out, whether inline or in a module's `tests.rs`.
    if (basename(file) === 'tests.rs') return;
    const code = readFileSync(file, 'utf8').split('#[cfg(test)]')[0];
    // An attribute that spans lines, such as a compiler diagnostic for the developer.
    let attribute = false;
    code.split('\n').forEach((text, index) => {
        if (attribute || /^\s*#\[.*\($/.test(text)) {
            attribute = !/^\s*\)\]/.test(text);
            return;
        }
        if (/^\s*(\/\/|#\[)/.test(text) || /\b(Message::new|errors\.add|debug_(tuple|struct))\(/.test(text)) return;
        for (const [, key] of text.matchAll(/\btrans\(\s*"([^"]+)"/g)) {
            if (!(key in catalog)) report(file, index + 1, `no message for "${key}" in the catalog`);
        }
        for (const [, literal] of text.matchAll(/"((?:[^"\\]|\\.)*)"/g)) {
            literals.add(literal);
            if (checkProse && prose.test(literal.replace(/\{[^}]*\}/g, ''))) {
                report(file, index + 1, `string "${literal}"`);
            }
        }
    });
}

// The registry's primitives (`components/ui`) are shadcn's files as its CLI writes them, with the registry's English
// defaults, which Halogen's components replace through the primitives' props.
sources.typescript
    .flatMap((dir) => files(dir, ['.ts', '.tsx']))
    .filter((file) => !/\.test\.tsx?$|schema\.gen\.ts$|\/components\/ui\/|\/hooks\/use-mobile\.ts$/.test(file))
    .forEach(lintReact);
panelModules.forEach((module) => files(join(sources.rust, module), ['.rs']).forEach((file) => lintRust(file)));
lookupModules
    .flatMap((module) =>
        module.endsWith('.rs') ? [join(sources.rust, module)] : files(join(sources.rust, module), ['.rs']),
    )
    .forEach((file) => lintRust(file, false));

for (const key of Object.keys(catalog)) {
    if (!literals.has(key) && !literals.has(key.replace(plural, ''))) {
        problems.push(`${relative(root, catalogPath)}: nothing looks up "${key}"`);
    }
}

if (problems.length) {
    console.error(`Write user-facing text in ${relative(root, catalogPath)} and look it up by key:\n`);
    console.error(problems.join('\n'));
    process.exit(1);
}
