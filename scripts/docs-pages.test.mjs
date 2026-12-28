// Checks `docs/` against the `writing-halogen-docs` skill: the sidebars, the front matter, the language blocks, the
// samples that each language includes from its Shop by region, the previews, the headings, links and anchors of each
// language's rendering. It reads the pages with the parser and plugins that halogenhq.dev uses.
import assert from "node:assert/strict";
import { existsSync, globSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { test } from "node:test";

import { frontmatter } from "fumadocs-core/content/md/frontmatter";
import { remarkGfm } from "fumadocs-core/mdx-plugins/remark-gfm";
import { remarkHeading } from "fumadocs-core/mdx-plugins/remark-heading";
import { remarkInclude } from "fumadocs-core/mdx-plugins/remark-include";
import { remarkLLMs } from "fumadocs-core/mdx-plugins/remark-llms";
import { replaceSource } from "fumadocs-core/mdx-plugins/stringifier";
import { toString } from "mdast-util-to-string";
import { remark } from "remark";
import remarkDirective from "remark-directive";

import {
  docs,
  includeTarget,
  isEarlierGuide,
  isInclude,
  isRendered,
  isRendererSample,
  isSeparator,
  knownMissing,
  languageOf,
  languageOfFile,
  languages,
  meta,
  pages,
  parse,
  read,
  remarkPhpImports,
  render,
  renderers,
  rendererSample,
  repository,
  source,
  sourceLine,
  walk,
} from "./docs-pages.mjs";

const slugs = languages.map(({ slug }) => slug);
const shop = Object.fromEntries(languages.map(({ slug, shop }) => [slug, join(repository, shop)]));
const at = (file, line) => `${relative(repository, file)}${line ? `:${line}` : ""}`;
// Where line `line` of a language's rendering of the page at `file` comes from.
const from = (file, line, language) =>
  isRendered(file) && language !== "shared"
    ? `${at(file, sourceLine(readFileSync(file, "utf8"), language, file, line))} (${language})`
    : at(file, line);
const isFile = (path) => statSync(path, { throwIfNoEntry: false })?.isFile() ?? false;
const isDir = (path) => statSync(path, { throwIfNoEntry: false })?.isDirectory() ?? false;

// The files under `dir` whose name ends with `extension`, outside build output and dependencies, sorted.
function files(dir, extension) {
  const exclude = ["**/target", "**/node_modules", "**/vendor"];
  return globSync(`**/*${extension}`, { cwd: dir, exclude })
    .map((file) => join(dir, file))
    .sort();
}

function folders(dir) {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => join(entry.parentPath, entry.name))
    .sort();
}

// `<page>.<language>.md`: the language of a page that holds one language's whole page.
function variantOf(file) {
  const variant = /\.([a-z]+)\.md$/.exec(basename(file))?.[1];
  return slugs.includes(variant) ? variant : undefined;
}

// What halogenhq.dev parses: remark-directive's `:30` or `halogen:doctor` in prose stays text, and each heading gets
// Fumadocs' ID.
function restoreDirectives(markdown) {
  return (tree) =>
    walk(tree, (node) => {
      if (!node.children) return;
      node.children = node.children.flatMap((child) =>
        (child.type === "textDirective" || child.type === "leafDirective") && !isInclude(child)
          ? [
              {
                type: "text",
                value: markdown.slice(child.position.start.offset, child.position.end.offset),
              },
            ]
          : [child],
      );
    });
}

// `key="value" key='value'` pairs, each key once, or undefined when the text isn't that.
function attributes(text) {
  const found = {};
  let rest = text.trim();
  while (rest) {
    const match = /^([^\s=]+)=(["'])(.*?)\2\s*/s.exec(rest);
    if (!match || match[1] in found) return;
    found[match[1]] = match[3];
    rest = rest.slice(match[0].length);
  }
  return found;
}

// A Markdown file as halogenhq.dev reads it: its front matter, headings, includes, code blocks and links, with the
// lines of the text that `markdown` is.
function analyze(markdown, file) {
  const { data, content, matter } = (() => {
    try {
      return { ...frontmatter(markdown), error: undefined };
    } catch (error) {
      return { data: undefined, content: markdown, matter: "", error };
    }
  })();
  const shift = matter.split("\n").length - 1;
  const line = (node) => node.position.start.line + shift;
  const processor = remark()
    .use(remarkDirective)
    .use(remarkGfm)
    .use(restoreDirectives, content)
    .use(remarkHeading, { generateToc: false });
  const tree = processor.runSync(processor.parse(content), { path: file, value: content });

  const page = {
    file,
    data,
    body: content,
    headings: [],
    includes: [],
    sequence: [],
    links: [],
    tables: [],
    loose: [],
  };
  walk(tree, (node) => {
    if (node.type === "heading") {
      page.headings.push({ depth: node.depth, id: node.data.hProperties.id, line: line(node) });
    } else if (isInclude(node)) {
      const { path, region } = includeTarget(node);
      const meta = attributes(node.attributes?.meta ?? "");
      const include = { line: line(node), path, region, attributes: node.attributes ?? {}, meta };
      include.file = resolve(dirname(file), path);
      page.includes.push(include);
      page.sequence.push(include);
      return "skip";
    } else if (node.type === "code") {
      page.sequence.push({ line: line(node), lang: node.lang ?? "", value: node.value });
    } else if (node.type === "link" || node.type === "image" || node.type === "definition") {
      page.links.push({ url: node.url, image: node.type === "image", line: line(node) });
    } else if (node.type === "table") {
      const [head, ...rows] = node.children;
      const names = head.children.map((cell) => toString(cell));
      page.tables.push({ line: line(node), names, rows: rows.length });
    } else if (node.type === "paragraph" && content.startsWith("::", node.position.start.offset)) {
      page.loose.push(line(node));
    }
  });
  return page;
}

// Each page that a language has, `page` to its rendering, and the shared pages.
const renderings = new Map(
  [...slugs, "shared"].map((language) => [
    language,
    new Map(pages(language).map(({ page, file }) => [page, analyze(read(file, language), file)])),
  ]),
);

// Every page's file, as written.
const written = files(docs, ".md").map((file) => analyze(readFileSync(file, "utf8"), file));

const anchors = new Map();

// The anchors of the Markdown file at `file` as `language` reads it.
function anchorsOf(file, language) {
  const key = `${language}:${file}`;
  if (!anchors.has(key)) {
    const markdown = isRendered(file) ? read(file, language) : readFileSync(file, "utf8");
    anchors.set(key, new Set(analyze(markdown, file).headings.map(({ id }) => id)));
  }
  return anchors.get(key);
}

// The IDs of a source file's regions, each opened by a `//#region <id>` line and closed by `//#endregion <id>`, as
// Fumadocs reads them. A formatter may put a space after the slashes, as PHP's does.
function regions(text) {
  const marked = (marker) =>
    new Set(
      text
        .split("\n")
        .map((line) => line.trim().replace(/^\/\/ #/, "//#"))
        .filter((line) => line.startsWith(marker))
        .map((line) => line.slice(marker.length).trim()),
    );
  const closed = marked("//#endregion ");
  return new Set([...marked("//#region ")].filter((id) => closed.has(id)));
}

// The lines of a source file's region, with the number of its first one.
function regionOf(file, id) {
  const lines = readFileSync(file, "utf8").split("\n");
  const marks = (marker) => (line) => line.trim().replace(/^\/\/ #/, "//#") === `//#${marker} ${id}`;
  const start = lines.findIndex(marks("region")) + 1;
  const end = lines.findIndex((line, index) => index >= start && marks("endregion")(line));
  return { line: start + 1, text: lines.slice(start, end).join("\n") };
}

const isSampleName = (name) => /^[a-z0-9]+(-[a-z0-9]+)*$/.test(name ?? "");
// Whether the page at `file` has text or a sample of `language`, or none of any language, as a page that they all share.
const isWritten = (file, language) => {
  const { body, includes } = written.find((page) => page.file === file);
  const names = (slug) => body.includes(`:::${slug}\n`) || body.includes(`:${slug}[`);
  const isShared =
    !variantOf(file) && !slugs.some(names) && !includes.some((include) => languageOfFile(include.file));
  return (
    isShared ||
    variantOf(file) === language ||
    includes.some((include) => languageOfFile(include.file) === language) ||
    names(language)
  );
};
// Each language's guide to a release, which holds the changes that its own hosts make.
const isUpgradeGuide = (page) => /^prologue\/upgrade\/\d/.test(page);
// Whether a language waits for the whole of `page`, or for its index when it names a folder.
const isListed = (page, language) =>
  isEarlierGuide(page, language) ||
  knownMissing.some(
    (entry) =>
      entry.language === language && !entry.section && [page, `${page}/index`].includes(entry.page),
  );

test("every folder lists its pages in its meta.json", () => {
  const problems = [];
  for (const folder of [docs, ...folders(docs)]) {
    if (!isFile(join(folder, "meta.json"))) {
      problems.push(`${at(folder)}: no meta.json`);
      continue;
    }
    const { title, index, pages: listed = [] } = meta(folder);
    if (typeof title !== "string") problems.push(`${at(folder)}/meta.json: no title`);
    const first = written.find(({ file }) => file === join(folder, "index.md"));
    if (index !== undefined && first?.data?.title !== title)
      problems.push(`${at(folder)}/index.md: title it \`${title}\`, since its menu says \`${index}\``);
    if (first && ["Introduction", "Getting Started"].includes(first.data?.title) && first.data.title !== title)
      problems.push(`${at(folder)}/index.md: title it \`${title}\` and put its word for the menu in \`index\``);
    const seen = new Set();
    for (const item of listed.filter((item) => !isSeparator(item))) {
      if (seen.has(item)) problems.push(`${at(folder)}/meta.json: \`${item}\` twice`);
      seen.add(item);
      const exists =
        isFile(join(folder, `${item}.md`)) ||
        (isRendered(join(folder, "x")) &&
          slugs.some((slug) => isFile(join(folder, `${item}.${slug}.md`)))) ||
        isFile(join(folder, item, "meta.json"));
      if (!exists || /[/.[!]/.test(item))
        problems.push(`${at(folder)}/meta.json: \`${item}\` is no page or folder here`);
    }
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const name = entry.isDirectory()
        ? entry.name
        : entry.name.endsWith(".md") &&
          entry.name.replace(new RegExp(`(\\.(${slugs.join("|")}))?\\.md$`), "");
      if (name && !(folder === docs && name === "shared") && !listed.includes(name)) {
        problems.push(`${at(join(folder, entry.name))}: list \`${name}\` in its meta.json`);
      }
      if (entry.isFile() && variantOf(entry.name) && isFile(join(folder, `${name}.md`))) {
        problems.push(
          `${at(join(folder, entry.name))}: ${name}.md is every language's page; keep one of them`,
        );
      }
    }
  }
  assert.deepEqual(problems, []);
});

const TYPES = ["tutorial", "how-to", "explanation", "reference"];
const KEYS = [
  "title",
  "description",
  "type",
  "related",
  "prerequisites",
  "filament",
  "roadmap",
  "api",
];

test("every page has its front matter", () => {
  const problems = [];
  for (const page of written) {
    const { data, file } = page;
    if (!data || typeof data !== "object") {
      problems.push(`${at(file)}: write its front matter`);
      continue;
    }
    for (const key of Object.keys(data).filter((key) => !KEYS.includes(key))) {
      problems.push(`${at(file)}: the front matter takes ${KEYS.join(", ")}, not \`${key}\``);
    }
    if (!data.title?.trim?.() || !data.description?.trim?.())
      problems.push(`${at(file)}: write its title and description`);
    if (!TYPES.includes(data.type)) problems.push(`${at(file)}: type it ${TYPES.join(", ")}`);
    if ("filament" in data && !data.filament?.trim?.())
      problems.push(`${at(file)}: name the Filament concept or drop \`filament\``);
    if ("api" in data) {
      const api = data.api ?? {};
      if (
        !isRendered(file) ||
        typeof api !== "object" ||
        Object.keys(api).some((key) => !slugs.includes(key))
      ) {
        problems.push(
          `${at(file)}: \`api\` maps each language, ${slugs.join(" or ")}, to its item`,
        );
      }
    }
    const entries = [...(data.related ?? []), ...(data.prerequisites ?? [])];
    const readers = isRendered(file)
      ? slugs.filter((slug) => !variantOf(file) || variantOf(file) === slug)
      : ["rust"];
    for (const entry of entries) {
      const missing = readers.filter((slug) => !source(entry, slug) && !isListed(entry, slug));
      if (missing.length)
        problems.push(`${at(file)}: \`${entry}\` is no page in ${missing.join(" and ")}`);
    }
    if (!page.body.trim()) problems.push(`${at(file)}: write the page body`);
  }
  assert.deepEqual(problems, []);
});

test("each language has the pages of Rust, apart from the known missing", () => {
  const problems = [];
  const rust = renderings.get("rust");
  const sections = new Map(
    written.map(({ file, headings }) => [file, new Set(headings.map(({ id }) => id))]),
  );
  const listed = new Set();
  for (const { language, page, section, task } of knownMissing) {
    const name = `known-missing.json: \`${page}${section ? `#${section}` : ""}\` in ${language}`;
    if (!slugs.includes(language) || language === "rust" || !/^T\d+\.\d+$/.test(task ?? ""))
      problems.push(`${name}: name its language and the task that writes it`);
    if (listed.has(name)) problems.push(`${name}: twice`);
    listed.add(name);
    if (!rust.has(page) || page.startsWith("prologue/upgrade/")) {
      problems.push(`${name}: the Rust docs have no such page that others mirror`);
    } else if (section && isListed(page, language)) {
      problems.push(`${name}: the whole page is listed`);
    } else if (section && !sections.get(rust.get(page).file).has(section)) {
      problems.push(`${name}: the page has no such heading`);
    } else if (!section && isWritten(rust.get(page).file, language)) {
      problems.push(`${name}: the page is written; take it off`);
    }
  }
  for (const { slug } of languages.filter(({ slug }) => slug !== "rust")) {
    const own = renderings.get(slug);
    for (const [page, { file, data }] of own) {
      const twin = rust.get(page);
      if (!twin) problems.push(`${at(file)}: the Rust docs have no \`${page}\``);
      else if (twin.data?.title !== data?.title || twin.data?.type !== data?.type) {
        problems.push(
          `${at(file)}: title it \`${twin.data?.title}\` and type it ${twin.data?.type}, as the Rust page`,
        );
      }
      if (!isUpgradeGuide(page) && !isWritten(file, slug))
        problems.push(`${at(file)}: write it for ${slug}, or list it in known-missing.json`);
    }
    for (const page of rust.keys()) {
      if (!own.has(page) && !isListed(page, slug) && !isUpgradeGuide(page))
        problems.push(`known-missing.json: list \`${page}\` for ${slug}`);
    }
  }
  assert.deepEqual(problems, []);
});

test("the pages include their samples", () => {
  const problems = [];
  const typed = ["prologue/upgrade", "getting-started/coming-from-filament"];
  for (const { file, sequence, includes, loose } of written) {
    // An upgrade guide shows the code before a change, and the guide for Filament's users Filament's beside it: no Shop
    // compiles those.
    const isTyped = ({ lang }) => slugs.includes(lang?.split(/[ ,{]/)[0]);
    const samples = typed.some((page) => file.startsWith(join(docs, page)))
      ? []
      : sequence.filter(isTyped);
    for (const { line } of samples) {
      problems.push(
        `${at(file, line)}: include the sample from its Shop, \`::include[<file>#<region>]\`, rather than typing it`,
      );
    }
    for (const line of loose) {
      problems.push(
        `${at(file, line)}: write the include as \`::include[<file>#<region>]{meta='title="…"'}\``,
      );
    }
    if (file.startsWith(join(docs, "shared"))) {
      for (const { line } of includes)
        problems.push(`${at(file, line)}: a sample belongs on a language's page`);
    }
  }
  assert.deepEqual(problems, []);
});

test("the language blocks and spans are well formed", () => {
  const problems = [];
  for (const file of files(docs, ".md")) {
    const markdown = readFileSync(file, "utf8");
    const body = frontmatter(markdown).content;
    const shift = markdown.slice(0, markdown.length - body.length).split("\n").length - 1;
    const where = (node) => at(file, node.position.start.line + shift);
    const visit = (node, block) => {
      const language = languageOf(node, body);
      if (node.type === "leafDirective" && slugs.includes(node.name)) {
        problems.push(
          `${where(node)}: a language's block is \`:::${node.name}\`, its span \`:${node.name}[…]\``,
        );
      }
      if (language !== undefined) {
        if (!isRendered(file)) {
          problems.push(`${where(node)}: a shared page has no language blocks`);
        } else if (variantOf(file)) {
          problems.push(
            `${where(node)}: a variant is one language's page; write it without blocks`,
          );
        } else if (block) {
          problems.push(`${where(node)}: a language block or span holds none`);
        } else if (
          Object.keys(node.attributes ?? {}).length ||
          node.children[0]?.data?.directiveLabel
        ) {
          problems.push(`${where(node)}: a language block or span takes no label or attributes`);
        } else if (node.children.length === 0) {
          problems.push(`${where(node)}: write the block's or span's text`);
        }
      }
      if (isInclude(node) && block) {
        const sample = languageOfFile(includeTarget(node).path);
        if (sample && sample !== block)
          problems.push(`${where(node)}: a ${sample} sample in a ${block} block`);
      }
      for (const child of node.children ?? []) visit(child, language ?? block);
    };
    visit(remark().use(remarkDirective).parse(body));
  }
  assert.deepEqual(problems, []);
});

const META_KEYS = ["title", "preview", "tab", "tab-group"];
const packages = join(repository, "packages");

// A Rust sample's region and each Go upgrade guide's: the IDs that the other Shops' regions take.
function samples() {
  const ids = new Set();
  for (const [page, { includes }] of renderings.get("rust")) {
    if (!isUpgradeGuide(page)) for (const { region } of includes) ids.add(region);
  }
  for (const [page, { includes }] of renderings.get("go")) {
    if (isUpgradeGuide(page)) for (const { region } of includes) ids.add(region);
  }
  return ids;
}

test("each include names a region of its language’s Shop", () => {
  const problems = [];
  const rustOn = (page) =>
    new Set(
      renderings
        .get("rust")
        .get(page)
        ?.includes.map(({ region }) => region),
    );
  const found = new Map();
  const regionsOf = (file) => {
    if (!found.has(file))
      found.set(file, isFile(file) ? regions(readFileSync(file, "utf8")) : new Set());
    return found.get(file);
  };
  for (const language of slugs) {
    for (const [page, { file, includes }] of renderings.get(language)) {
      for (const include of includes) {
        const where = () => from(file, include.line, language);
        // The test of the renderers' samples checks these.
        if (include.file.startsWith(`${packages}${sep}`)) continue;
        const sample = languageOfFile(include.file);
        const home = sample ? [shop[sample]] : Object.values(shop);
        if (!isFile(include.file) || !home.some((dir) => include.file.startsWith(`${dir}${sep}`))) {
          problems.push(`${where()}: \`${include.path}\` is no file of a Shop`);
          continue;
        }
        if (sample && sample !== language)
          problems.push(`${where()}: a ${sample} sample on a ${language} page`);
        if (!include.meta) {
          problems.push(`${where()}: write the attributes as {meta='title="…" preview="…"'}`);
          continue;
        }
        for (const key of Object.keys(include.attributes).filter(
          (key) => !["lang", "meta"].includes(key),
        )) {
          problems.push(`${where()}: an include takes \`lang\` and \`meta\`, not \`${key}\``);
        }
        for (const key of Object.keys(include.meta).filter((key) => !META_KEYS.includes(key))) {
          problems.push(`${where()}: the meta takes \`title\` and \`preview\`, not \`${key}\``);
        }
        const rejected = include.file.startsWith(join(shop.rust, "tests", "compile_fail") + sep);
        const lang = include.attributes.lang;
        if (rejected && lang !== "rust,compile_fail")
          problems.push(`${where()}: mark the rejected sample \`lang="rust,compile_fail"\``);
        if (!rejected && lang !== undefined)
          problems.push(`${where()}: \`lang="${lang}"\` is for a case of tests/compile_fail`);
        if (rejected && !isFile(include.file.replace(/\.rs$/, ".stderr"))) {
          problems.push(
            `${where()}: run \`TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail\``,
          );
        }
        if (language === "rust" || isUpgradeGuide(page)) {
          if (!include.region.includes("/") || !include.region.split("/").every(isSampleName)) {
            problems.push(
              `${where()}: name the region \`<section>/<page>/<name>\`, not \`${include.region}\``,
            );
          }
        } else if (!rustOn(page).has(include.region)) {
          problems.push(
            `${where()}: the Rust page \`${page}\` includes no \`${include.region}\`: include a region by its Rust sample's ID`,
          );
        }
        if (!regionsOf(include.file).has(include.region)) {
          problems.push(`${where()}: ${at(include.file)} has no region \`${include.region}\``);
        }
      }
    }
  }
  assert.deepEqual(problems, []);
});

test("a sample is code of the reader’s application", () => {
  const problems = [];
  for (const language of slugs) {
    for (const [page, { includes }] of renderings.get(language)) {
      if (isUpgradeGuide(page)) continue;
      for (const { file, region, meta } of includes.filter(({ file }) => languageOfFile(file))) {
        const { line, text } = regionOf(file, region);
        const home = /.*(?:\bDocs\\|\bshop\/docs\/).*/.exec(text)?.[0].trim();
        if (home)
          problems.push(`${at(file, line)}: the reader has no \`${home}\`. Leave the line out, or move the class`);
        const declared = [
          ...text.matchAll(/^(?:final |abstract |readonly )*(?:class|enum|interface|trait) (\w+)/gm),
        ].map(([, name]) => name);
        if (
          language === "php" &&
          declared.length > 0 &&
          !declared.includes(basename(meta?.title ?? "", ".php"))
        )
          problems.push(`${at(file, line)}: \`${meta?.title}\` isn't the file of \`${declared[0]}\``);
      }
    }
  }
  assert.deepEqual(problems, []);
});

// A setter for the panel that the reader has, which a page shows without the file around it.
const isPanelChain = ({ meta, text }) =>
  /(?:PanelProvider\.php|\/panel\.(?:go|rs)|admin\/mod\.rs)$/.test(meta?.title ?? "") &&
  /^\s*(?:return \$panel\b|->|\.|[A-Z]\w*[([])/.test(text);
// The other first samples without imports, with their reason.
const withoutImports = {
  "plugins/publish-a-plugin": { php: "a configuration file needs none" },
  "production/queues-and-files": { rust: "a macro writes the whole migration" },
  "reference/configuration": { php: "a configuration file needs none" },
  "users/company-login": { php: "a configuration file needs none" },
  "resources/file-library": { go: "models of plain types need none" },
  "tutorial/actions-and-dashboard": {
    rust: "a method for a policy that the reader has",
    go: "a function for a file of policies that the reader has",
    php: "a method for a policy that the reader has",
  },
  "tutorial/catalog": { go: "a type of strings needs none", php: "an enum needs none" },
};

test("a page’s first sample is one that a reader can paste, with its imports", () => {
  const imports = { rust: /^ *(?:pub )?use /m, go: /^import /m, php: /^use /m };
  const problems = [];
  for (const language of slugs) {
    for (const [page, { includes }] of renderings.get(language)) {
      const first = includes.find(({ file }) => languageOfFile(file));
      if (isUpgradeGuide(page) || !first) continue;
      const { line, text } = regionOf(first.file, first.region);
      const lacks = !imports[language].test(text) && !isPanelChain({ meta: first.meta, text });
      const reason = withoutImports[page]?.[language];
      if (lacks && !reason) {
        problems.push(`${at(first.file, line)}: the first sample of ${page} lacks its imports`);
      }
      if (!lacks && reason) problems.push(`${page} (${language}): withoutImports lists it, but it needs no exception`);
    }
  }
  assert.deepEqual(problems, []);
});

test("every region of a Shop is a sample of a page", () => {
  const problems = [];
  const included = new Set();
  for (const { includes } of renderings.get("rust").values()) {
    for (const { file, region } of includes) included.add(`${file}#${region}`);
  }
  for (const file of files(shop.rust, ".rs")) {
    for (const region of regions(readFileSync(file, "utf8"))) {
      if (!included.has(`${file}#${region}`)) {
        problems.push(`${at(file)}: no page includes the region \`${region}\` of this file`);
      }
    }
  }
  const ids = samples();
  const translated = languages.filter(({ slug }) => slug !== "rust");
  for (const file of translated.flatMap(({ slug, extensions }) =>
    extensions.flatMap((extension) => files(shop[slug], extension)),
  )) {
    for (const region of [...regions(readFileSync(file, "utf8"))].filter(
      (region) => !ids.has(region),
    )) {
      problems.push(
        `${at(file)}: the region \`${region}\` is no Rust sample's: name it after the sample it translates`,
      );
    }
  }
  assert.deepEqual(problems, []);
});

// The sources of Rust Shop's library and of its docs crates' libraries, which build no tests.
const libraries = [
  join(shop.rust, "src"),
  ...readdirSync(join(shop.rust, "docs"))
    .map((crate) => join(shop.rust, "docs", crate, "src"))
    .filter(isDir),
];

test("every renderer has each sample of the pages", () => {
  const problems = [];
  const included = new Set();
  for (const { file, includes } of written) {
    for (const { path, region, line } of includes) {
      if (/\/packages\//.test(path) && !isRendererSample(path))
        problems.push(`${at(file, line)}: write \`{renderer}\` for the renderer in \`${path}\``);
      if (!isRendererSample(path)) continue;
      if (!path.endsWith(".{ext}")) problems.push(`${at(file, line)}: end \`${path}\` with \`.{ext}\``);
      for (const { slug, title } of renderers) {
        const sample = rendererSample(path, file, slug);
        const found = sample && resolve(dirname(file), sample);
        if (!found) {
          problems.push(`${at(file, line)}: ${title} has no ${path.replace(/^.*\/samples\//, "")}`);
        } else if (region && !regions(readFileSync(found, "utf8")).has(region)) {
          problems.push(`${at(file, line)}: ${at(found)} has no region \`${region}\``);
        }
        included.add(found);
      }
    }
  }
  for (const { slug } of renderers) {
    for (const file of files(join(packages, slug, "samples"), "").filter(isFile)) {
      if (!included.has(file)) problems.push(`${at(file)}: no page includes this sample`);
    }
  }
  assert.ok(renderers.length > 0);
  assert.deepEqual(problems, []);
});

test("every test sample is in a test target", () => {
  const problems = [];
  for (const file of libraries.flatMap((library) => files(library, ".rs"))) {
    const lines = readFileSync(file, "utf8")
      .split("\n")
      .map((line) => line.trim());
    for (const region of regions(lines.join("\n"))) {
      const start = lines.indexOf(`//#region ${region}`);
      const end = lines.indexOf(`//#endregion ${region}`, start);
      if (
        lines
          .slice(start, end)
          .some((line) => line.startsWith("#[test]") || line.startsWith("#[laravel::test"))
      ) {
        problems.push(
          `${at(file)}: the region \`${region}\` holds a test, which runs only from a file of tests/`,
        );
      }
    }
  }
  assert.deepEqual(problems, []);
});

test("the quoted errors are the compiler’s", () => {
  const problems = [];
  for (const { file, sequence } of renderings.get("rust").values()) {
    let quotes;
    for (const item of sequence) {
      if ("region" in item) {
        quotes =
          item.attributes.lang === "rust,compile_fail"
            ? item.file.replace(/\.rs$/, ".stderr")
            : undefined;
        continue;
      }
      if (item.lang === "text" && quotes) {
        const output = isFile(quotes)
          ? readFileSync(quotes, "utf8")
              .split("\n")
              .map((line) => line.trimEnd())
          : [];
        for (const line of item.value.split("\n").filter((line) => line.startsWith("error"))) {
          if (!output.includes(line.trimEnd()))
            problems.push(`${from(file, item.line, "rust")}: ${at(quotes)} has no \`${line}\``);
        }
      }
      quotes = undefined;
    }
  }
  assert.deepEqual(problems, []);
});

test("every preview has its scene", () => {
  const problems = [];
  for (const { file, includes } of written) {
    for (const include of includes.filter(({ meta }) => meta?.preview !== undefined)) {
      const where = at(file, include.line);
      if (!include.meta.preview.trim())
        problems.push(`${where}: describe what the preview shows in \`preview\``);
      else if (!libraries.some((library) => include.file.startsWith(`${library}${sep}`))) {
        problems.push(`${where}: only a sample of a Rust library has a preview`);
      } else if (!isFile(join(repository, "conformance", "previews", `${include.region}.json`))) {
        problems.push(`${where}: freeze its scene in conformance/previews/${include.region}.json`);
      }
    }
  }
  assert.deepEqual(problems, []);
});

// The headings under the sections of the page at `file` that `language` waits for.
function missingHeadings(file, page, language) {
  const cut = new Set();
  let depth;
  for (const heading of analyze(read(file, "rust"), file).headings) {
    if (depth !== undefined && heading.depth <= depth) depth = undefined;
    const isCut = knownMissing.some(
      (entry) => entry.language === language && entry.page === page && entry.section === heading.id,
    );
    if (isCut) depth ??= heading.depth;
    if (depth !== undefined) cut.add(heading.id);
  }
  return cut;
}

test("a table shows a reader no other language’s column, and at least one row", () => {
  const problems = [];
  const titles = languages.map(({ title }) => title);
  for (const [language, pages] of renderings) {
    for (const { file, tables } of pages.values()) {
      for (const { line, names, rows } of tables) {
        if (language !== "shared" && names.some((name) => titles.includes(name)))
          problems.push(`${from(file, line, language)}: ${names.join(" | ")}`);
        if (rows === 0) problems.push(`${from(file, line, language)}: the table has no row`);
      }
    }
  }
  assert.deepEqual(problems, []);
});

test("each language’s rendering of a page has its headings", () => {
  const problems = [];
  // An upgrade guide leaves out the sections that ask nothing of a language.
  const upgrades = join(docs, "prologue", "upgrade", "0-");
  for (const { file } of written.filter(({ file }) => isRendered(file) && !variantOf(file))) {
    if (file.startsWith(upgrades)) continue;
    const [first, ...others] = slugs.map((language) => ({
      language,
      ids: analyze(read(file, language), file)
        .headings.filter(({ depth }) => depth <= 3)
        .map(({ id }) => id),
    }));
    const page = relative(docs, file).replaceAll(sep, "/").replace(/\.md$/, "");
    for (const other of others.filter(({ language }) => source(page, language))) {
      const cut = missingHeadings(file, page, other.language);
      const ids = first.ids.filter((id) => !cut.has(id));
      if (JSON.stringify(ids) !== JSON.stringify(other.ids)) {
        const missing = ids.filter((id) => !other.ids.includes(id));
        const extra = other.ids.filter((id) => !first.ids.includes(id));
        problems.push(
          `${at(file)}: ${other.language}'s headings differ from ${first.language}'s, without ${JSON.stringify(missing)}, with ${JSON.stringify(extra)}, or in another order`,
        );
      }
    }
  }
  assert.deepEqual(problems, []);
});

// The blob URL of the repository's `main`, whose files and anchors resolve in the checkout.
const BLOB = "https://github.com/halogenhq/halogen/blob/main/";

// Every link of `page`, as `language` reads it, whose file or anchor doesn't resolve. A relative link stays inside
// `root`; a docs page links relatively, and its images are the site's.
function brokenLinks({ file, links }, root, language) {
  const isDocs = file.startsWith(`${docs}${sep}`);
  const broken = [];
  for (const { url, image, line } of links) {
    const [path, anchor = ""] = url.split("#");
    let target;
    let inside = root;
    if (url.startsWith(BLOB)) {
      target = join(repository, decodeURI(path.slice(BLOB.length)));
      inside = repository;
    } else if (/^(https?|mailto):/.test(url) || (image && isDocs)) {
      continue;
    } else if (isDocs && path.startsWith("/")) {
      broken.push(`${from(file, line, language)}: ${url} (link to the page's file, relatively)`);
      continue;
    } else {
      target = path ? resolve(dirname(file), decodeURI(path)) : file;
    }
    const found = existsSync(target) && (target === inside || target.startsWith(`${inside}${sep}`));
    const anchored =
      !anchor || !target.endsWith(".md") || (found && anchorsOf(target, language).has(anchor));
    if (!found || !anchored) broken.push(`${from(file, line, language)}: ${url}`);
  }
  return broken;
}

test("the links and anchors resolve in each rendering", () => {
  const broken = [];
  for (const [language, pages] of renderings) {
    for (const page of pages.values())
      broken.push(...brokenLinks(page, docs, language === "shared" ? "rust" : language));
  }
  for (const readme of [
    "README.md",
    "examples/forge/README.md",
    "examples/forge/coverage-map.md",
    "rust/examples/demo/README.md",
    "rust/examples/shop/README.md",
    "go/examples/shop/README.md",
    "php/examples/shop/README.md",
  ]) {
    const file = join(repository, readme);
    broken.push(...brokenLinks(analyze(readFileSync(file, "utf8"), file), repository, "rust"));
  }
  for (const crate of ["rust/halogen", "rust/halogen-react"]) {
    const file = join(repository, crate, "README.md");
    broken.push(
      ...brokenLinks(analyze(readFileSync(file, "utf8"), file), join(repository, crate), "rust"),
    );
  }
  assert.deepEqual(broken, []);
});

test("a page renders each language’s blocks, spans, includes and links", () => {
  const file = join(docs, "widgets", "stats.md");
  const page = [
    "---",
    "title: T",
    "---",
    "",
    "Call :rust[`Stat::new`]:go[`widgets.NewStat`] first.",
    ":::rust",
    "Rust alone, with [routes](../reference/routes.rust.md#names).",
    ":::",
    "",
    ":::go",
    "## Go heading",
    ":::",
    "",
    '::include[../../rust/examples/shop/src/a.rs#widgets/stats/1]{meta=\'title="a.rs" preview="Cards."\'}',
    "",
    "::include[../../go/examples/shop/a.go#widgets/stats/1]{meta='title=\"a.go\"'}",
    "",
    "End :go[only Go].",
    "",
  ].join("\n");
  assert.equal(
    render(page, "rust", file),
    [
      "---",
      "title: T",
      "---",
      "",
      "Call `Stat::new` first.",
      "",
      "Rust alone, with [routes](../reference/routes.rust.md#names).",
      "",
      '::include[../../rust/examples/shop/src/a.rs#widgets/stats/1]{meta=\'title="a.rs" preview="Cards."\'}',
      "",
      "End.",
      "",
    ].join("\n"),
  );
  assert.equal(
    render(page, "go", file),
    [
      "---",
      "title: T",
      "---",
      "",
      "Call `widgets.NewStat` first.",
      "",
      "## Go heading",
      "",
      '::include[../../go/examples/shop/a.go#widgets/stats/1]{meta=\'title="a.go" preview="Cards."\'}',
      "",
      "End only Go.",
      "",
    ].join("\n"),
  );
  const twoFiles = [
    '::include[../../rust/examples/shop/src/a.rs#widgets/stats/1]{meta=\'title="a.rs" preview="Cards."\'}',
    "::include[../../php/examples/shop/a.php#widgets/stats/1]{meta='title=\"a.php\"'}",
    "::include[../../php/examples/shop/b.php#widgets/stats/1]{meta='title=\"b.php\"'}",
    "",
  ].join("\n\n");
  assert.equal(
    render(twoFiles, "php", file).trim(),
    [
      "::include[../../php/examples/shop/a.php#widgets/stats/1]{meta='title=\"a.php\"'}",
      '::include[../../php/examples/shop/b.php#widgets/stats/1]{meta=\'title="b.php" preview="Cards."\'}',
    ].join("\n\n"),
  );
  assert.equal(
    render("See [routes](../reference/routes.rust.md).\n", "go", file),
    "See [routes](../reference/routes.go.md).\n",
  );
  assert.deepEqual(
    [
      sourceLine(page, "rust", file, 7),
      sourceLine(page, "rust", file, 9),
      sourceLine(page, "go", file, 9),
    ],
    [7, 14, 16],
  );
});

test("a table with a column for each language keeps the reader’s", () => {
  const file = join(docs, "widgets", "stats.md");
  const page = [
    "Text.",
    "",
    "| Option | Rust | Go | PHP | Does |",
    "|---|---|:--|--:|---|",
    "| Limit | `max_items` | `MaxItems` | `maxItems` | :rust[One.]:go[Two \\| three.]:php[Four.] |",
    "| Lock | `lock` | | `lock` | Locks. |",
    "",
    "| Place | Rust | Go | PHP |",
    "|---|---|---|---|",
    "| Top | `Place::Top` | `PlaceTop` | |",
    "",
    "| Halogen | Laravel Rust | Laravel Go |",
    "|---|---|---|",
    "| 0.7 | 0.5 | 0.5 |",
    "",
  ].join("\n");
  const support = page.split("\n").slice(-4).join("\n");
  assert.equal(
    render(page, "go", file),
    [
      "Text.",
      "",
      "| Option | Method | Does |",
      "|---|:--|---|",
      "| Limit | `MaxItems` | Two \\| three. |",
      "",
      "| Place | In code |",
      "|---|---|",
      "| Top | `PlaceTop` |",
      "",
      support,
    ].join("\n"),
  );
  assert.match(render(page, "php", file), /^\| Limit \| `maxItems` \| Four\. \|\n\| Lock \| `lock` \| Locks\. \|$/m);
  assert.deepEqual(
    [sourceLine(page, "go", file, 5), sourceLine(page, "go", file, 9)],
    [5, 10],
  );
});

test("a sample of the renderers is a tab for each, and plain for one", () => {
  const file = join(docs, "widgets", "index.md");
  const page = [
    "::include[../../packages/{renderer}/samples/widgets/index/halogen/components/packing-line.{ext}]{meta='title=\"packing-line.{ext}\"'}",
    "",
    ":::php",
    "```sh",
    "php artisan halogen:install --renderer={renderer}",
    "```",
    ":::",
    "",
    '```css {title="theme.css"}',
    "@import '@halogenhq/{renderer}/app.css';",
    "```",
    "",
  ].join("\n");
  const [react] = renderers;
  const vue = { slug: "vue", title: "Vue" };
  assert.deepEqual(react, { slug: "react", title: "React" });
  assert.equal(
    render(page, "php", file, [], [react]),
    [
      "::include[../../packages/react/samples/widgets/index/halogen/components/packing-line.tsx]{meta='title=\"packing-line.tsx\"'}",
      "",
      "```sh",
      "php artisan halogen:install --renderer=react",
      "```",
      "",
      '```css {title="theme.css"}',
      "@import '@halogenhq/react/app.css';",
      "```",
      "",
    ].join("\n"),
  );
  assert.equal(
    render(page, "go", file, [], [react, vue]),
    [
      '::include[../../packages/react/samples/widgets/index/halogen/components/packing-line.tsx]{meta=\'title="packing-line.tsx" tab="React" tab-group="renderer"\'}',
      "",
      '::include[../../packages/vue/samples/widgets/index/halogen/components/packing-line.vue]{meta=\'title="packing-line.vue" tab="Vue" tab-group="renderer"\'}',
      "",
      '```css title="theme.css" tab="React" tab-group="renderer"',
      "@import '@halogenhq/react/app.css';",
      "```",
      "",
      '```css title="theme.css" tab="Vue" tab-group="renderer"',
      "@import '@halogenhq/vue/app.css';",
      "```",
      "",
    ].join("\n"),
  );
  // `{ext}` stays for a renderer that has no such sample, which the test of the samples names.
  assert.match(
    render(page, "go", file, [], [{ slug: "solid", title: "Solid" }]),
    /packages\/solid\/samples\/widgets\/index\/halogen\/components\/packing-line\.\{ext\}/,
  );
});

test("a rendering leaves out what the language waits for", () => {
  const file = join(docs, "widgets", "stats.md");
  const page = [
    "See [the chart](charts.md), [colors](#set-a-color) and [labels](#labels).",
    "",
    "## Labels",
    "",
    "Text.",
    "",
    "## Colors [#set-a-color]",
    "",
    "### Shades",
    "",
    "Text.",
    "",
    "## Last",
    "",
  ].join("\n");
  const missing = [
    { language: "php", page: "widgets/charts", task: "T1.1" },
    { language: "php", page: "widgets/stats", section: "set-a-color", task: "T1.1" },
  ];
  assert.equal(
    render(page, "php", file, missing).split("\n## ")[0],
    "See the chart, colors and [labels](#labels).\n",
  );
  assert.deepEqual(
    analyze(render(page, "php", file, missing), file).headings.map(({ id }) => id),
    ["labels", "last"],
  );
  assert.equal(render(page, "go", file, missing), page);
});

test("a PHP sample shows the imports that its section hasn’t shown, by the reader’s names", async () => {
  const processor = remark()
    .use(remarkDirective)
    .use(remarkInclude)
    .use(remarkPhpImports, { replaceSource })
    .use(remarkLLMs, { _data: true })
    .use(function () {
      this.compiler = (_tree, file) => file.data.markdown;
    });
  const samples = async (value, path) => {
    const found = [];
    walk(parse(String(await processor.process({ path, value }))), (node) => {
      if (node.type === "code" && node.lang === "php") found.push(node.value);
    });
    return found;
  };
  const include = (path, region, title) =>
    `::include[../../php/examples/shop/docs/${path}#${region}]{meta='title="${title}"'}`;
  const found = await samples(
    [
      "## Defining options",
      include("forms/select.php", "forms/select/4", "app/Admin/OrderResource.php"),
      include("forms/select.php", "forms/select/9", "app/Admin/CustomerResource.php"),
      "## Grouping",
      include("forms/select.php", "forms/select/4", "app/Admin/OrderResource.php"),
      include("app/Actions/Menu/Stock.php", "actions/placing-actions/4", "app/Admin/Stock.php"),
      include("app/Tables/EmptyList/ProductResource.php", "tables/layout/empty-state-2", "app/Admin/ProductResource.php"),
      include("app/Nested/OrderResource.php", "resources/nested-resources/sub-navigation", "app/Admin/OrderResource.php"),
    ].join("\n\n"),
    join(docs, "forms", "x.md"),
  );
  const imports = found.map((code) => code.match(/^use .*;$/gm) ?? []);

  assert.equal(found[0], "use Halogen\\Form\\Select;\n\nSelect::enum($order->status),");
  assert.deepEqual(imports[1], ["use App\\Enums\\Newsletter;"]);
  assert.equal(found[2], found[0]);
  // The Shop has these classes in its own `Docs`, and the pages show them in files of the reader’s.
  assert.ok(imports[3].includes("use App\\Admin\\Actions\\ArchiveSoldOut;"));
  assert.ok(imports[4].includes("use App\\Admin\\Actions\\SyncSupplierCatalog;"));
  // The reader’s resources share a namespace.
  assert.ok(found[5].includes("OrderItemResource::class"));
  assert.ok(!imports[5].some((line) => line.includes("OrderItemResource")));

  const problems = [];
  for (const [page, { body, file }] of renderings.get("php")) {
    const lines = (await samples(body, file)).flatMap((code) => code.match(/^use Docs\\.*/gm) ?? []);
    for (const line of lines) {
      problems.push(`${page}: no page shows the class of \`${line}\`. Move it to a folder that autoloads as \`App\``);
    }
  }
  assert.deepEqual(problems, []);
});

test("anchors follow Fumadocs and custom IDs", () => {
  const { headings } = analyze(
    "## `max_length`\n## Select::relationship\n## Look\n## Look\n## Export some columns [#export]\n## Run halogen:doctor\n",
    join(docs, "x.md"),
  );
  assert.deepEqual(
    headings.map(({ id }) => id),
    ["max_length", "selectrelationship", "look", "look-1", "export", "run-halogendoctor"],
  );
});

test("includes and regions read as Fumadocs reads them", () => {
  const file = join(docs, "forms", "select.md");
  const page = analyze(
    [
      "---\ntitle: T\ndescription: D\ntype: how-to\n---\n\nIntro\n\n",
      "::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/2]",
      '{lang="rust,compile_fail" meta=\'title="src/admin/resources/products.rs" preview="A select."\'}\n\n',
      "```text\nerror[E0277]: no\n```\n",
    ].join(""),
    file,
  );
  assert.equal(page.data.type, "how-to");
  const [include] = page.includes;
  assert.equal(include.line, 9);
  assert.equal(include.path, "../../rust/examples/shop/docs/forms-fields/src/select.rs");
  assert.equal(include.region, "forms/select/2");
  assert.equal(include.attributes.lang, "rust,compile_fail");
  assert.equal(include.meta.preview, "A select.");
  assert.equal(page.sequence[1].lang, "text");
  assert.deepEqual(
    regions(
      "//#region forms/select/1\nfn a() {}\n//#endregion forms/select/1\n    //#region forms/select/2\n",
    ),
    new Set(["forms/select/1"]),
  );
  assert.ok(
    isSampleName("3") && isSampleName("edit-of") && !isSampleName("Edit") && !isSampleName(""),
  );
});
