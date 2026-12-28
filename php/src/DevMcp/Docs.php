<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Illuminate\Container\Attributes\Singleton;
use Illuminate\Support\Str;

/**
 * The docs of this version, searched and read as `conformance/dev-mcp/search.json` says.
 *
 * @internal
 *
 * @phpstan-type Section array{depth: int, heading: string, markdown: string}
 * @phpstan-type Page array{page: string, title: string, sections: list<Section>}
 * @phpstan-type Entry array{page: Page, section: Section, places: array<string, int>}
 */
#[Singleton]
final class Docs
{
    private const int MATCHES = 10;

    private const int MATCHES_OF_A_PAGE = 3;

    private const int EXCERPT = 300;

    private const int LEAD = 60;

    private const array ASIDE = ['shared/', 'prologue/upgrade/'];

    /** @var list<Entry> Each section, with what every word that it holds counts there. */
    private array $entries {
        get => $this->entries ??= $this->index();
    }

    /** @var list<Page> */
    private array $pages {
        get => $this->pages ??= $this->load();
    }

    /** @param string|null $path The docs' directory, for a test of others. */
    public function __construct(private readonly ?string $path = null) {}

    /** @return list<array{page: string, title: string, heading: string, excerpt: string}> */
    public function search(string $query, ?string $page): array
    {
        $sought = array_values(array_unique(array_column(self::words($query, names: false), 0)));
        if ($sought === []) {
            throw new Refusal('`query` holds no word to look for.');
        }
        $rarity = [];
        foreach ($sought as $word) {
            $holding = count(array_filter($this->entries, fn (array $entry): bool => isset($entry['places'][$word])));
            $rarity[$word] = $holding === 0 ? 0 : strlen(decbin(intdiv(count($this->entries), $holding)));
        }
        $scores = [];
        foreach ($this->entries as $at => $entry) {
            $held = array_intersect_key($entry['places'], $rarity);
            if ($held !== [] && ($page === null || $entry['page']['page'] === $page || str_starts_with($entry['page']['page'], "{$page}/"))) {
                $score = count($held) * array_sum(array_map(fn (int|string $word, int $place): int => $rarity[$word] * $place, array_keys($held), $held));
                $scores[$at] = Str::startsWith($entry['page']['page'], self::ASIDE) ? $score : 2 * $score;
            }
        }
        arsort($scores);
        $matches = $ofPage = [];
        foreach (array_keys($scores) as $at) {
            ['page' => $found, 'section' => $section] = $this->entries[$at];
            $ofPage[$found['page']] = ($ofPage[$found['page']] ?? 0) + 1;
            if ($ofPage[$found['page']] > self::MATCHES_OF_A_PAGE) {
                continue;
            }
            $matches[] = ['page' => $found['page'], 'title' => $found['title'], 'heading' => $section['heading'], 'excerpt' => self::excerpt($section['markdown'], $sought)];
            if (count($matches) === self::MATCHES) {
                break;
            }
        }

        return $matches;
    }

    /** @return array{page: string, title: string, markdown: string} */
    public function read(string $path, ?string $heading): array
    {
        $page = array_find($this->pages, fn (array $page): bool => $page['page'] === $path)
            ?? throw new Refusal("The docs have no page `{$path}`. Find one with `search-docs`.");
        $sections = $heading === null ? $page['sections'] : self::under($page, $heading);
        $blocks = array_merge(...array_map(fn (array $section): array => [str_repeat('#', $section['depth'])." {$section['heading']}", $section['markdown']], $sections));

        return ['page' => $page['page'], 'title' => $page['title'], 'markdown' => implode("\n\n", array_filter($blocks, fn (string $block): bool => $block !== ''))];
    }

    /**
     * @param  Page  $page
     * @return list<Section>
     */
    private static function under(array $page, string $heading): array
    {
        $start = array_find_key($page['sections'], fn (array $section): bool => mb_strtolower($section['heading']) === mb_strtolower($heading))
            ?? throw new Refusal("`{$page['page']}` has no section `{$heading}`. Its sections: ".implode('; ', array_column($page['sections'], 'heading')).'.');
        $rest = array_slice($page['sections'], $start + 1);
        $end = array_find_key($rest, fn (array $section): bool => $section['depth'] <= $page['sections'][$start]['depth']) ?? count($rest);

        return array_slice($page['sections'], $start, $end + 1);
    }

    /** @return list<Page> */
    private function load(): array
    {
        $path = $this->path ?? dirname(__DIR__, 2).'/docs';
        if (! is_file("{$path}/README.md")) {
            throw new Refusal('This build of Halogen holds no docs. Read them at https://halogenhq.dev.');
        }
        $pages = [];
        foreach (explode("\n", (string) file_get_contents("{$path}/README.md")) as $line) {
            if (str_starts_with($line, '- [')) {
                $file = Str::before(Str::after($line, ']('), ')');
                $sections = self::sections((string) file_get_contents("{$path}/{$file}"));
                $pages[] = ['page' => Str::chopEnd(Str::chopEnd($file, '.md'), '/index'), 'title' => $sections[0]['heading'], 'sections' => $sections];
            }
        }

        return $pages;
    }

    /** @return non-empty-list<Section> */
    private static function sections(string $markdown): array
    {
        // A page starts with its title.
        $lines = explode("\n", $markdown);
        $section = ['depth' => 1, 'heading' => substr(array_shift($lines), 2), 'markdown' => ''];
        $sections = [];
        $fence = 0;
        foreach ($lines as $line) {
            $text = trim($line);
            $backticks = strspn($text, '`');
            if ($fence > 0) {
                $fence = $backticks >= $fence && $backticks === strlen($text) ? 0 : $fence;
            } elseif ($backticks >= 3) {
                $fence = $backticks;
            } elseif (preg_match('/^(#{1,6}) (.+)$/', $line, $heading) === 1) {
                $sections[] = $section;
                $section = ['depth' => strlen($heading[1]), 'heading' => $heading[2], 'markdown' => ''];

                continue;
            }
            $section['markdown'] .= "{$line}\n";
        }

        return array_map(fn (array $section): array => [...$section, 'markdown' => trim($section['markdown'])], [...$sections, $section]);
    }

    /** @return list<Entry> */
    private function index(): array
    {
        $entries = [];
        foreach ($this->pages as $page) {
            $ofPage = array_fill_keys(array_column(self::words("{$page['page']} {$page['title']}"), 0), 6);
            foreach ($page['sections'] as $section) {
                $places = $ofPage;
                foreach (array_unique(array_column(self::words($section['heading']), 0)) as $word) {
                    $places[$word] = ($places[$word] ?? 0) + 4;
                }
                foreach (array_count_values(array_column(self::words($section['markdown']), 0)) as $word => $count) {
                    $places[$word] = ($places[$word] ?? 0) + min($count, 3);
                }
                $entries[] = ['page' => $page, 'section' => $section, 'places' => $places];
            }
        }

        return $entries;
    }

    /** @return list<array{string, int}> Each word with the byte that it starts at. With `$names`, one such as `TextInput` is a word too. */
    private static function words(string $text, bool $names = true): array
    {
        preg_match_all('/[A-Za-z0-9]+/', $text, $runs, PREG_OFFSET_CAPTURE);
        $words = [];
        foreach ($runs[0] as [$run, $at]) {
            $parts = preg_split('/(?<=[a-z0-9])(?=[A-Z])/', $run, flags: PREG_SPLIT_OFFSET_CAPTURE) ?: [];
            foreach ($names && count($parts) > 1 ? [[$run, 0], ...$parts] : $parts as [$part, $offset]) {
                $word = strtolower($part);
                $words[] = [strlen($word) > 3 && str_ends_with($word, 's') && ! str_ends_with($word, 'ss') ? substr($word, 0, -1) : $word, $at + $offset];
            }
        }

        return $words;
    }

    /** @param list<string> $sought */
    private static function excerpt(string $markdown, array $sought): string
    {
        $text = trim((string) preg_replace('/\s+/u', ' ', $markdown));
        $length = mb_strlen($text);
        if ($length <= self::EXCERPT) {
            return $text;
        }
        $first = array_find(self::words($text), fn (array $word): bool => in_array($word[0], $sought, true));
        $start = max(0, mb_strlen(substr($text, 0, $first[1] ?? 0)) - self::LEAD);
        if ($start > 0) {
            $space = mb_strpos($text, ' ', $start - 1);
            $start = $space === false ? 0 : $space + 1;
        }
        $end = $start + self::EXCERPT;
        if ($end >= $length) {
            return ($start > 0 ? '…' : '').mb_substr($text, $start);
        }
        $space = mb_strrpos(mb_substr($text, $start, self::EXCERPT + 1), ' ');

        return ($start > 0 ? '…' : '').mb_substr($text, $start, $space === false ? self::EXCERPT : $space).'…';
    }
}
