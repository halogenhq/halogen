<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use Halogen\Theme;

/**
 * What a theme's stylesheet loads, and why the panel can't serve it.
 *
 * @internal
 */
final class ThemeFiles
{
    private const string TOKENS = <<<'REGEX'
        ~/\*.*?(?:\*/|$)
        |(?<string>"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')
        |\burl\(\s*(?<url>"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|(?:\\.|[^)\\])*?)\s*\)
        |@(?<rule>import|font-face)\b
        |(?<mark>[{};])~xsi
        REGEX;

    /** @var array<string, true> */
    private array $read = [];

    /** @var list<string> */
    private array $problems = [];

    private function __construct(private readonly Theme $theme) {}

    /** @return list<string> */
    public static function problems(Theme $theme): array
    {
        $files = new self($theme);
        is_file("{$theme->directory}/".Theme::STYLESHEET)
            ? $files->read(Theme::STYLESHEET)
            : $files->problems[] = '['.$theme->directory.'] has no '.Theme::STYLESHEET.'. Ship the build with the package.';

        return $files->problems;
    }

    private function read(string $file): void
    {
        if (isset($this->read[$file])) {
            return;
        }
        $this->read[$file] = true;
        foreach (self::loads((string) file_get_contents("{$this->theme->directory}/{$file}")) as [$url, $directive]) {
            $problem = match (true) {
                $url === '', $url[0] === '#' => null,
                stripos($url, 'data:') === 0 => $directive === 'img-src' ? null : "The panel's policy takes no data: URL in {$directive}: ship the file with the theme.",
                preg_match('~^(?://|[a-z][a-z0-9+.-]*:)~i', $url) === 1 => "The panel's policy takes no other site's in {$directive}: ship the file with the theme.",
                $url[0] === '/' => "That is the application's public directory, which has no file of the theme: name it relative to {$file}.",
                default => $this->local($file, $url, $directive),
            };
            if ($problem !== null) {
                $this->problems[] = "{$file} loads [".mb_strimwidth($url, 0, 80, '...')."]. {$problem}";
            }
        }
    }

    private function local(string $from, string $url, string $directive): ?string
    {
        $parts = [];
        foreach (explode('/', dirname($from).'/'.preg_replace('/[?#].*/s', '', $url)) as $part) {
            if ($part === '..' && array_pop($parts) === null) {
                return 'It lies outside the theme.';
            }
            if (! in_array($part, ['', '.', '..'], true)) {
                $parts[] = $part;
            }
        }
        $file = implode('/', $parts);
        if (! is_file("{$this->theme->directory}/{$file}")) {
            return "The theme has no {$file}.";
        }
        if ($directive === 'style-src') {
            $this->read($file);
        }

        return null;
    }

    /** @return list<array{string, 'font-src'|'img-src'|'style-src'}> Each URL, with the directive of the policy that its load asks. */
    private static function loads(string $css): array
    {
        preg_match_all(self::TOKENS, $css, $tokens, PREG_SET_ORDER | PREG_UNMATCHED_AS_NULL);
        $loads = [];
        $rule = '';
        foreach ($tokens as $token) {
            if ($token['rule'] !== null) {
                $rule = strtolower($token['rule']);
            } elseif ($token['mark'] !== null) {
                $rule = $token['mark'] === '}' || $token['mark'] === ';' && $rule === 'import' ? '' : $rule;
            } elseif ($token['url'] !== null || $token['string'] !== null && $rule === 'import') {
                $loads[] = [self::unescape($token['url'] ?? $token['string'] ?? ''), ['import' => 'style-src', 'font-face' => 'font-src'][$rule] ?? 'img-src'];
                $rule = $rule === 'import' ? '' : $rule;
            }
        }

        return $loads;
    }

    private static function unescape(string $url): string
    {
        $url = trim($url);
        if ($url !== '' && in_array($url[0], ['"', "'"], true)) {
            $url = substr($url, 1, -1);
        }

        return trim((string) preg_replace_callback('/\\\\(?:([0-9a-f]{1,6})\s?|(.))/si', fn (array $found): string => $found[1] !== '' ? mb_chr((int) hexdec($found[1])) ?: '' : $found[2], $url));
    }
}
